//! First playable move-selection baseline.
//!
//! This milestone intentionally does not claim strategic strength. The
//! selector is deterministic and legality-first; deeper search and evaluation
//! are introduced in later milestones.

use cwf_core::{
    Color, GameStatus, Move, MoveGenerationError, MoveKind, PieceKind, Position, game_status,
    generate_legal_moves,
};

/// Selects one legal move, preferring immediate mate, promotions, and captures.
///
/// Ties are resolved by the stable order returned by the core move generator.
/// This is a correctness baseline, not a strength-oriented search algorithm.
pub fn choose_move(position: &Position) -> Result<Option<Move>, MoveGenerationError> {
    let moves = generate_legal_moves(position)?;
    let mut best: Option<(i32, Move)> = None;

    for chess_move in moves {
        let mut next = position.clone();
        if next.make_move(chess_move).is_err() {
            continue;
        }

        let score = match game_status(&next)? {
            GameStatus::Checkmate { winner } if winner == position.side_to_move() => 1_000_000,
            GameStatus::Stalemate => -1_000_000,
            _ => move_preference_score(position, chess_move),
        };

        if best.is_none_or(|(best_score, _)| score > best_score) {
            best = Some((score, chess_move));
        }
    }

    Ok(best.map(|(_, chess_move)| chess_move))
}

fn move_preference_score(position: &Position, chess_move: Move) -> i32 {
    let captured_value = if chess_move.kind() == MoveKind::EnPassant {
        100
    } else {
        position
            .piece_at(chess_move.to())
            .map(|piece| piece_value(piece.kind()))
            .unwrap_or(0)
    };

    let promotion_value = match chess_move.kind() {
        MoveKind::Promotion(kind) | MoveKind::PromotionCapture(kind) => piece_value(kind),
        _ => 0,
    };

    captured_value * 10 + promotion_value
}

const fn piece_value(kind: PieceKind) -> i32 {
    match kind {
        PieceKind::Pawn => 10,
        PieceKind::Knight | PieceKind::Bishop => 30,
        PieceKind::Rook => 50,
        PieceKind::Queen => 90,
        PieceKind::King => 0,
    }
}

/// Returns the colour whose turn it is.
pub const fn side_to_move(position: &Position) -> Color {
    position.side_to_move()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn selector_always_returns_a_generated_legal_move() {
        let position = Position::startpos();
        let selected = choose_move(&position).unwrap().unwrap();
        assert!(generate_legal_moves(&position).unwrap().contains(&selected));
    }

    #[test]
    fn selector_finds_a_mate_in_one() {
        let position = Position::from_fen("7k/8/5KQ1/8/8/8/8/8 w - - 0 1").unwrap();
        let selected = choose_move(&position).unwrap().unwrap();
        let mut after = position.clone();
        after.make_move(selected).unwrap();
        assert_eq!(
            game_status(&after),
            Ok(GameStatus::Checkmate {
                winner: Color::White
            })
        );
    }

    #[test]
    fn terminal_position_has_no_selected_move() {
        let position = Position::from_fen("7k/6Q1/5K2/8/8/8/8/8 b - - 0 1").unwrap();
        assert_eq!(choose_move(&position), Ok(None));
    }
}
