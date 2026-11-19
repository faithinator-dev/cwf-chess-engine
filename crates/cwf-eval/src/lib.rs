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

    score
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
