use crate::{PieceKind, Square};

/// The special meaning, if any, attached to a move.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum MoveKind {
    Quiet,
    Capture,
    DoublePawnPush,
    EnPassant,
    KingSideCastle,
    QueenSideCastle,
    Promotion(PieceKind),
    PromotionCapture(PieceKind),
}

/// A move between two board squares.
///
/// This is a data type only; legality is determined by the position/rules layer.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct Move {
    from: Square,
    to: Square,
    kind: MoveKind,
}

impl Move {
    pub const fn new(from: Square, to: Square, kind: MoveKind) -> Self {
        Self { from, to, kind }
    }

    pub const fn from(self) -> Square {
        self.from
    }

    pub const fn to(self) -> Square {
        self.to
    }

    pub const fn kind(self) -> MoveKind {
        self.kind
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stores_move_fields() {
        let from = Square::from_algebraic("e2").unwrap();
        let to = Square::from_algebraic("e4").unwrap();
        let chess_move = Move::new(from, to, MoveKind::DoublePawnPush);

        assert_eq!(chess_move.from(), from);
        assert_eq!(chess_move.to(), to);
        assert_eq!(chess_move.kind(), MoveKind::DoublePawnPush);
    }
}
