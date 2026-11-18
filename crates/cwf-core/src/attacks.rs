use crate::{Color, PieceKind, Position, Square};

/// Returns whether a square is attacked by at least one piece of a colour.
///
/// This is geometric attack status; it does not test whether the attacking
/// move would expose that side's own king.
pub fn is_square_attacked(position: &Position, square: Square, by_color: Color) -> bool {
    let target_file = i16::from(square.file());
    let target_rank = i16::from(square.rank());

    for index in 0_u8..64 {
        let from = Square::from_index(index).expect("valid board index");
        let Some(piece) = position.piece_at(from) else {
            continue;
        };
        if piece.color() != by_color {
            continue;
        }

        let df = target_file - i16::from(from.file());
        let dr = target_rank - i16::from(from.rank());
        let file_distance = df.abs();
        let rank_distance = dr.abs();

        let attacks = match piece.kind() {
            PieceKind::Pawn => match piece.color() {
                Color::White => dr == 1 && file_distance == 1,
                Color::Black => dr == -1 && file_distance == 1,
            },
            PieceKind::Knight => {
                (file_distance == 1 && rank_distance == 2)
                    || (file_distance == 2 && rank_distance == 1)
            }
            PieceKind::King => {
                file_distance <= 1
                    && rank_distance <= 1
                    && (file_distance != 0 || rank_distance != 0)
            }
            PieceKind::Bishop => {
                file_distance == rank_distance
                    && file_distance != 0
                    && ray_is_clear(position, from, square)
            }
            PieceKind::Rook => (df == 0) != (dr == 0) && ray_is_clear(position, from, square),
            PieceKind::Queen => {
                ((file_distance == rank_distance && file_distance != 0) || ((df == 0) != (dr == 0)))
                    && ray_is_clear(position, from, square)
            }
        };

        if attacks {
            return true;
        }
    }
    false
}

fn ray_is_clear(position: &Position, from: Square, to: Square) -> bool {
    let file_step = (i16::from(to.file()) - i16::from(from.file())).signum();
    let rank_step = (i16::from(to.rank()) - i16::from(from.rank())).signum();
    let mut file = i16::from(from.file()) + file_step;
    let mut rank = i16::from(from.rank()) + rank_step;

    while file != i16::from(to.file()) || rank != i16::from(to.rank()) {
        let index = (rank * 8 + file) as u8;
        let square = Square::from_index(index).expect("ray remains on board");
        if position.piece_at(square).is_some() {
            return false;
        }
        file += file_step;
        rank += rank_step;
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Piece, Position};

    #[test]
    fn detects_knight_and_pawn_attacks() {
        let mut position = Position::empty();
        position.set_piece(
            Square::from_algebraic("e4").unwrap(),
            Some(Piece::new(Color::White, PieceKind::Knight)),
        );
        position.set_piece(
            Square::from_algebraic("d5").unwrap(),
            Some(Piece::new(Color::Black, PieceKind::Pawn)),
        );

        assert!(is_square_attacked(
            &position,
            Square::from_algebraic("f6").unwrap(),
            Color::White
        ));
        assert!(is_square_attacked(
            &position,
            Square::from_algebraic("e4").unwrap(),
            Color::Black
        ));
        assert!(!is_square_attacked(
            &position,
            Square::from_algebraic("e4").unwrap(),
            Color::White
        ));
    }

    #[test]
    fn sliding_attacks_stop_at_blockers() {
        let mut position = Position::empty();
        position.set_piece(
            Square::from_algebraic("a1").unwrap(),
            Some(Piece::new(Color::White, PieceKind::Rook)),
        );
        position.set_piece(
            Square::from_algebraic("a3").unwrap(),
            Some(Piece::new(Color::White, PieceKind::Pawn)),
        );

        assert!(is_square_attacked(
            &position,
            Square::from_algebraic("a2").unwrap(),
            Color::White
        ));
        assert!(!is_square_attacked(
            &position,
            Square::from_algebraic("a4").unwrap(),
            Color::White
        ));
    }

    #[test]
    fn detects_diagonal_bishop_attacks() {
        let mut position = Position::empty();
        position.set_piece(
            Square::from_algebraic("c1").unwrap(),
            Some(Piece::new(Color::Black, PieceKind::Bishop)),
        );
        assert!(is_square_attacked(
            &position,
            Square::from_algebraic("g5").unwrap(),
            Color::Black
        ));
    }
}
