//! Terminal-position and draw-rule detection.
//!
//! Repetition draws require game-history tracking and are intentionally not
//! inferred from a single Position. The fifty-move rule is exposed as a claim
//! check; the seventy-five-move rule is automatic.

use crate::{
    Color, GameHistory, MoveGenerationError, PieceKind, Position, Square, generate_legal_moves,
};

/// The current rules-level status of a position.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum GameStatus {
    Ongoing,
    Checkmate { winner: Color },
    Stalemate,
    DrawBySeventyFiveMoveRule,
    DrawByFivefoldRepetition,
    DrawByInsufficientMaterial,
}

/// Returns the current status, rejecting positions that do not contain both kings.
pub fn game_status(position: &Position) -> Result<GameStatus, MoveGenerationError> {
    for color in [Color::White, Color::Black] {
        if position.king_square(color).is_none() {
            return Err(MoveGenerationError::MissingKing(color));
        }
    }

    let legal_moves = generate_legal_moves(position)?;
    if legal_moves.is_empty() {
        return if position.is_in_check(position.side_to_move()) == Some(true) {
            Ok(GameStatus::Checkmate {
                winner: position.side_to_move().opposite(),
            })
        } else {
            Ok(GameStatus::Stalemate)
        };
    }

    if position.halfmove_clock() >= 150 {
        return Ok(GameStatus::DrawBySeventyFiveMoveRule);
    }

    if has_insufficient_material(position) {
        return Ok(GameStatus::DrawByInsufficientMaterial);
    }

    Ok(GameStatus::Ongoing)
}

/// Returns the rules status including automatic fivefold repetition.
pub fn game_status_with_history(
    position: &Position,
    history: &GameHistory,
) -> Result<GameStatus, MoveGenerationError> {
    let status = game_status(position)?;
    if status == GameStatus::Ongoing && history.is_fivefold_repetition(position) {
        return Ok(GameStatus::DrawByFivefoldRepetition);
    }
    Ok(status)
}

/// Three occurrences make a threefold-repetition draw claim available.
pub fn can_claim_threefold_repetition(position: &Position, history: &GameHistory) -> bool {
    history.can_claim_threefold_repetition(position)
}

/// The fifty-move rule is claimable after 100 half-moves, not automatic.
pub const fn can_claim_fifty_move_draw(position: &Position) -> bool {
    position.halfmove_clock() >= 100
}

/// Detects conservative, well-defined dead-material cases.
///
/// This recognizes king versus king, king plus one minor piece versus king,
/// and bishop-only positions where every bishop is confined to the same
/// square colour. It deliberately does not guess at more complex cases.
pub fn has_insufficient_material(position: &Position) -> bool {
    let mut bishops = 0_u8;
    let mut bishop_square_colour: Option<u8> = None;
    let mut non_king_pieces = 0_u8;

    for index in 0_u8..64 {
        let square = Square::from_index(index).expect("board index");
        let Some(piece) = position.piece_at(square) else {
            continue;
        };
        if piece.kind() == PieceKind::King {
            continue;
        }
        non_king_pieces = non_king_pieces.saturating_add(1);
        match piece.kind() {
            PieceKind::Bishop => {
                bishops = bishops.saturating_add(1);
                let colour = (square.file() + square.rank()) % 2;
                if bishop_square_colour.is_some_and(|known| known != colour) {
                    return false;
                }
                bishop_square_colour = Some(colour);
            }
            PieceKind::Knight if non_king_pieces == 1 => {}
            _ => return false,
        }
    }

    non_king_pieces == 0 || (bishops == non_king_pieces) || non_king_pieces == 1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn identifies_checkmate_and_stalemate() {
        let mate = Position::from_fen("7k/6Q1/5K2/8/8/8/8/8 b - - 0 1").unwrap();
        assert_eq!(
            game_status(&mate),
            Ok(GameStatus::Checkmate {
                winner: Color::White
            })
        );

        let stalemate = Position::from_fen("7k/5Q2/6K1/8/8/8/8/8 b - - 0 1").unwrap();
        assert_eq!(game_status(&stalemate), Ok(GameStatus::Stalemate));
    }

    #[test]
    fn fivefold_repetition_is_an_automatic_draw() {
        let position = Position::startpos();
        let mut history = GameHistory::new(&position);
        for _ in 0..4 {
            history.record(&position);
        }
        assert_eq!(
            game_status_with_history(&position, &history),
            Ok(GameStatus::DrawByFivefoldRepetition)
        );
    }

    #[test]
    fn identifies_conservative_insufficient_material_cases() {
        for fen in [
            "7k/8/8/8/8/8/8/7K w - - 0 1",
            "7k/8/8/8/8/8/8/6BK w - - 0 1",
            "7k/8/8/8/8/8/8/5N1K w - - 0 1",
            "7k/8/8/8/8/4B3/8/2B4K w - - 0 1",
        ] {
            let position = Position::from_fen(fen).unwrap();
            assert!(has_insufficient_material(&position), "{fen}");
        }
    }

    #[test]
    fn opposite_coloured_bishops_are_not_classified_as_dead_material() {
        let position = Position::from_fen("7k/8/8/8/8/8/8/2B2B1K w - - 0 1").unwrap();
        assert!(!has_insufficient_material(&position));
    }

    #[test]
    fn does_not_misclassify_material_that_can_mate() {
        let position = Position::from_fen("7k/8/8/8/8/8/8/5N1K w - - 0 1").unwrap();
        // K+N vs K is dead; adding a pawn is not.
        let with_pawn = Position::from_fen("7k/8/8/8/8/8/P7/5N1K w - - 0 1").unwrap();
        assert!(has_insufficient_material(&position));
        assert!(!has_insufficient_material(&with_pawn));
    }

    #[test]
    fn fifty_move_claim_is_distinct_from_automatic_seventy_five_move_draw() {
        let claimable = Position::from_fen("7k/8/8/8/8/8/8/7K w - - 100 1").unwrap();
        assert!(can_claim_fifty_move_draw(&claimable));
        assert_eq!(
            game_status(&claimable),
            Ok(GameStatus::DrawByInsufficientMaterial)
        );

        let at_150 = Position::from_fen("7k/8/8/8/8/8/8/R6K w - - 150 1").unwrap();
        assert_eq!(
            game_status(&at_150),
            Ok(GameStatus::DrawBySeventyFiveMoveRule)
        );
    }
}
