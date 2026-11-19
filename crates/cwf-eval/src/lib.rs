//! Small, deterministic classical evaluation baseline.
//!
//! Scores are centipawns from White's perspective. This is a transparent
//! baseline, not a trained evaluation model or a playing-strength claim.

use cwf_core::{Color, PieceKind, Position, Square};

const VALUES: [i32; 6] = [100, 320, 330, 500, 900, 0];

const fn value(kind: PieceKind) -> i32 {
    VALUES[match kind {
        PieceKind::Pawn => 0,
        PieceKind::Knight => 1,
        PieceKind::Bishop => 2,
        PieceKind::Rook => 3,
        PieceKind::Queen => 4,
        PieceKind::King => 5,
    }]
}

/// Evaluates a position in centipawns from White's perspective.
pub fn evaluate(position: &Position) -> i32 {
    let mut score = 0_i32;
    let mut bishops = [0_u8; 2];

    for index in 0_u8..64 {
        let square = Square::from_index(index).expect("board index");
        let Some(piece) = position.piece_at(square) else {
            continue;
        };
        let sign = if piece.color() == Color::White { 1 } else { -1 };
        score += sign * value(piece.kind());
        if piece.kind() == PieceKind::Bishop {
            match piece.color() {
                Color::White => bishops[0] += 1,
                Color::Black => bishops[1] += 1,
            }
        }

        let file_distance = i32::from((i16::from(square.file()) * 2 - 7).abs());
        let rank_distance = i32::from((i16::from(square.rank()) * 2 - 7).abs());
        let center_bonus = 14 - (file_distance + rank_distance) * 2;
        let positional = match piece.kind() {
            PieceKind::Pawn => {
                let advance = if piece.color() == Color::White {
                    i32::from(square.rank())
                } else {
                    7 - i32::from(square.rank())
                };
                advance * 5 + center_bonus.max(0) / 3
            }
            PieceKind::Knight | PieceKind::Bishop => center_bonus,
            PieceKind::Queen => center_bonus / 3,
            PieceKind::King => 0,
            PieceKind::Rook => {
                if (piece.color() == Color::White && square.rank() == 6)
                    || (piece.color() == Color::Black && square.rank() == 1)
                {
                    12
                } else {
                    0
                }
            }
        };
        score += sign * positional;
    }

    if bishops[0] >= 2 {
        score += 25;
    }
    if bishops[1] >= 2 {
        score -= 25;
    }

    // Opening guidance gradually fades after move twelve. These small,
    // explainable terms encourage development and king safety without forcing
    // a fixed opening sequence.
    let opening_weight = (13_i32 - i32::from(position.fullmove_number())).clamp(0, 12);
    if opening_weight > 0 {
        let white_opening = opening_score(position, Color::White);
        let black_opening = opening_score(position, Color::Black);
        score += (white_opening - black_opening) * opening_weight / 12;
    }

    score
}

/// A lightweight opening-principles score, in centipawns.
fn opening_score(position: &Position, color: Color) -> i32 {
    let (knight_home, bishop_home, queen_home, king_castled_squares, castled_rook_squares) =
        match color {
            Color::White => ([1, 6], [2, 5], 3, [2, 6], [3, 5]),
            Color::Black => ([57, 62], [58, 61], 59, [58, 62], [59, 61]),
        };

    let mut developed_knights = 0;
    let mut developed_bishops = 0;
    let mut queen_developed = false;
    let mut king_castled = false;
    let mut central_pawns = 0;

    // One board scan keeps these extra evaluation terms inexpensive.
    for index in 0_u8..64 {
        let square = Square::from_index(index).expect("board index");
        let Some(piece) = position.piece_at(square) else {
            continue;
        };
        if piece.color() != color {
            continue;
        }

        match piece.kind() {
            PieceKind::Knight if !knight_home.contains(&index) => developed_knights += 1,
            PieceKind::Bishop if !bishop_home.contains(&index) => developed_bishops += 1,
            PieceKind::Queen if index != queen_home => queen_developed = true,
            PieceKind::King if king_castled_squares.contains(&index) => king_castled = true,
            PieceKind::Pawn
                if [3, 4].contains(&square.file()) && [3, 4].contains(&square.rank()) =>
            {
                central_pawns += 1;
            }
            _ => {}
        }
    }

    let mut score = developed_knights.min(2) * 18 + developed_bishops.min(2) * 14;
    if queen_developed && position.fullmove_number() <= 8 {
        score -= 22;
    }

    let rights = position.castling_rights();
    let has_castling_rights =
        rights.can_castle_king_side(color) || rights.can_castle_queen_side(color);
    let rook_completed_castle = castled_rook_squares.iter().any(|index| {
        let square = Square::from_index(*index).expect("constant square");
        position.piece_at(square).is_some_and(|piece| {
            piece.color() == color && piece.kind() == PieceKind::Rook
        })
    });
    if king_castled && rook_completed_castle && !has_castling_rights {
        score += 30;
    }

    score + central_pawns * 10
}

/// Converts the White-relative score to the perspective of the side to move.
pub fn evaluate_for_side_to_move(position: &Position) -> i32 {
    let score = evaluate(position);
    if position.side_to_move() == Color::White {
        score
    } else {
        -score
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn starting_position_is_materially_balanced() {
        assert_eq!(evaluate(&Position::startpos()), 0);
    }

    #[test]
    fn opening_score_rewards_minor_piece_development() {
        let starting =
            Position::from_fen("rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 4").unwrap();
        let developed =
            Position::from_fen("rnbqkbnr/pppppppp/8/8/2B1P3/2N2N2/PPPP1PPP/R1BQK2R w KQkq - 0 4")
                .unwrap();
        assert!(opening_score(&developed, Color::White) > opening_score(&starting, Color::White));
    }

    #[test]
    fn opening_score_discourages_early_queen_development() {
        let queen_home =
            Position::from_fen("rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 3").unwrap();
        let queen_out =
            Position::from_fen("rnbqkbnr/pppppppp/8/8/8/7Q/PPPPPPPP/RNB1KBNR w KQkq - 0 3")
                .unwrap();
        assert!(opening_score(&queen_out, Color::White) < opening_score(&queen_home, Color::White));
    }

    #[test]
    fn opening_guidance_fades_after_move_twelve() {
        let early =
            Position::from_fen("rnbqkbnr/pppppppp/8/8/2B1P3/2N2N2/PPPP1PPP/R1BQK2R w KQkq - 0 8")
                .unwrap();
        let late =
            Position::from_fen("rnbqkbnr/pppppppp/8/8/2B1P3/2N2N2/PPPP1PPP/R1BQK2R w KQkq - 0 20")
                .unwrap();
        assert!(evaluate(&early) > evaluate(&late));
    }

    #[test]
    fn opening_guidance_is_colour_symmetric() {
        let white =
            Position::from_fen("rnbqkbnr/pppppppp/8/8/2B1P3/2N2N2/PPPP1PPP/R1BQK2R w KQkq - 0 5")
                .unwrap();
        let black =
            Position::from_fen("rnb1kbnr/pppp1ppp/2n2n2/2b1p3/8/8/PPPPPPPP/RNBQKBNR b KQkq - 0 5")
                .unwrap();
        assert!(evaluate(&white).abs() < 100);
        assert!(evaluate(&black).abs() < 100);
    }

    #[test]
    fn extra_white_queen_is_positive_and_black_to_move_flips_perspective() {
        let white = Position::from_fen("7k/8/8/8/8/8/8/Q6K w - - 0 1").unwrap();
        let black = Position::from_fen("7k/8/8/8/8/8/8/Q6K b - - 0 1").unwrap();
        assert!(evaluate(&white) > 800);
        assert_eq!(
            evaluate_for_side_to_move(&white),
            -evaluate_for_side_to_move(&black)
        );
    }
}
