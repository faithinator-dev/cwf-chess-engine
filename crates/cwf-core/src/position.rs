use crate::{Color, Piece, Square};

/// The four castling permissions stored in a position.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub struct CastlingRights(u8);

impl CastlingRights {
    const WHITE_KING_SIDE: u8 = 1 << 0;
    const WHITE_QUEEN_SIDE: u8 = 1 << 1;
    const BLACK_KING_SIDE: u8 = 1 << 2;
    const BLACK_QUEEN_SIDE: u8 = 1 << 3;

    pub const NONE: Self = Self(0);
    pub const ALL: Self = Self(0b1111);

    pub const fn new(bits: u8) -> Option<Self> {
        if bits & !0b1111 == 0 {
            Some(Self(bits))
        } else {
            None
        }
    }

    pub const fn bits(self) -> u8 {
        self.0
    }

    pub const fn can_castle_king_side(self, color: Color) -> bool {
        let flag = match color {
            Color::White => Self::WHITE_KING_SIDE,
            Color::Black => Self::BLACK_KING_SIDE,
        };
        self.0 & flag != 0
    }

    pub const fn can_castle_queen_side(self, color: Color) -> bool {
        let flag = match color {
            Color::White => Self::WHITE_QUEEN_SIDE,
            Color::Black => Self::BLACK_QUEEN_SIDE,
        };
        self.0 & flag != 0
    }

    pub fn revoke_color(&mut self, color: Color) {
        let flags = match color {
            Color::White => Self::WHITE_KING_SIDE | Self::WHITE_QUEEN_SIDE,
            Color::Black => Self::BLACK_KING_SIDE | Self::BLACK_QUEEN_SIDE,
        };
        self.0 &= !flags;
    }

    pub fn revoke_king_side(&mut self, color: Color) {
        let flag = match color {
            Color::White => Self::WHITE_KING_SIDE,
            Color::Black => Self::BLACK_KING_SIDE,
        };
        self.0 &= !flag;
    }

    pub fn revoke_queen_side(&mut self, color: Color) {
        let flag = match color {
            Color::White => Self::WHITE_QUEEN_SIDE,
            Color::Black => Self::BLACK_QUEEN_SIDE,
        };
        self.0 &= !flag;
    }
}

/// A chess position and the rule state needed to interpret it.
///
/// Construction is intentionally explicit. This type does not yet validate
/// whether an arbitrary arrangement is a legal chess position.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Position {
    board: [Option<Piece>; Square::COUNT],
    side_to_move: Color,
    castling_rights: CastlingRights,
    en_passant_target: Option<Square>,
    halfmove_clock: u16,
    fullmove_number: u16,
}

impl Position {
    /// Creates an empty board with White to move and default rule state.
    pub const fn empty() -> Self {
        Self {
            board: [None; Square::COUNT],
            side_to_move: Color::White,
            castling_rights: CastlingRights::NONE,
            en_passant_target: None,
            halfmove_clock: 0,
            fullmove_number: 1,
        }
    }

    pub const fn piece_at(&self, square: Square) -> Option<Piece> {
        self.board[square.index() as usize]
    }

    pub fn set_piece(&mut self, square: Square, piece: Option<Piece>) {
        self.board[square.index() as usize] = piece;
    }

    pub const fn side_to_move(&self) -> Color {
        self.side_to_move
    }

    pub fn set_side_to_move(&mut self, color: Color) {
        self.side_to_move = color;
    }

    pub const fn castling_rights(&self) -> CastlingRights {
        self.castling_rights
    }

    pub fn set_castling_rights(&mut self, rights: CastlingRights) {
        self.castling_rights = rights;
    }

    pub const fn en_passant_target(&self) -> Option<Square> {
        self.en_passant_target
    }

    pub fn set_en_passant_target(&mut self, target: Option<Square>) {
        self.en_passant_target = target;
    }

    pub const fn halfmove_clock(&self) -> u16 {
        self.halfmove_clock
    }

    pub fn set_halfmove_clock(&mut self, halfmove_clock: u16) {
        self.halfmove_clock = halfmove_clock;
    }

    pub const fn fullmove_number(&self) -> u16 {
        self.fullmove_number
    }

    pub fn set_fullmove_number(&mut self, fullmove_number: u16) {
        self.fullmove_number = fullmove_number;
    }
}

impl Default for Position {
    fn default() -> Self {
        Self::empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::PieceKind;

    #[test]
    fn empty_position_has_expected_defaults() {
        let position = Position::empty();
        assert_eq!(position.side_to_move(), Color::White);
        assert_eq!(position.castling_rights(), CastlingRights::NONE);
        assert_eq!(position.en_passant_target(), None);
        assert_eq!(position.halfmove_clock(), 0);
        assert_eq!(position.fullmove_number(), 1);
    }

    #[test]
    fn stores_and_retrieves_pieces() {
        let mut position = Position::empty();
        let square = Square::from_algebraic("a1").unwrap();
        let rook = Piece::new(Color::White, PieceKind::Rook);

        position.set_piece(square, Some(rook));
        assert_eq!(position.piece_at(square), Some(rook));
        position.set_piece(square, None);
        assert_eq!(position.piece_at(square), None);
    }

    #[test]
    fn castling_rights_can_be_revoked_by_colour() {
        let mut rights = CastlingRights::ALL;
        rights.revoke_color(Color::White);

        assert!(!rights.can_castle_king_side(Color::White));
        assert!(!rights.can_castle_queen_side(Color::White));
        assert!(rights.can_castle_king_side(Color::Black));
        assert!(rights.can_castle_queen_side(Color::Black));
    }

    #[test]
    fn rejects_unknown_castling_bits() {
        assert!(CastlingRights::new(0b1_0000).is_none());
    }
}
