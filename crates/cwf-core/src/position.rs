use crate::{Color, Piece, PieceKind, Square};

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
/// Construction is explicit; FEN parsing validates structure, not full legality.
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
    pub fn set_halfmove_clock(&mut self, value: u16) {
        self.halfmove_clock = value;
    }
    pub const fn fullmove_number(&self) -> u16 {
        self.fullmove_number
    }
    pub fn set_fullmove_number(&mut self, value: u16) {
        self.fullmove_number = value;
    }

    /// Returns a deterministic Zobrist-style hash of this position.
    ///
    /// Piece placement, side to move, castling rights, and en-passant file are
    /// included. Halfmove and fullmove clocks are excluded.
    pub fn zobrist_hash(&self) -> u64 {
        crate::zobrist::hash_position(self)
    }

    /// Finds the king belonging to a colour, if the board contains one.
    pub fn king_square(&self, color: Color) -> Option<Square> {
        (0_u8..64).find_map(|index| {
            let square = Square::from_index(index)?;
            match self.piece_at(square) {
                Some(piece) if piece.color() == color && piece.kind() == PieceKind::King => {
                    Some(square)
                }
                _ => None,
            }
        })
    }

    /// Returns whether the colour's king is attacked, or None if no king exists.
    pub fn is_in_check(&self, color: Color) -> Option<bool> {
        let king = self.king_square(color)?;
        Some(crate::is_square_attacked(self, king, color.opposite()))
    }
}

/// Information required to reverse any successfully applied move exactly.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MoveUndo {
    from: Square,
    to: Square,
    moved: Piece,
    captured: Option<(Square, Piece)>,
    rook_move: Option<(Square, Square, Piece)>,
    side: Color,
    castling: CastlingRights,
    en_passant: Option<Square>,
    halfmove: u16,
    fullmove: u16,
}

/// Structural move-application errors. King-safety and full move legality are
/// intentionally handled by the forthcoming legal-move layer.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum MoveError {
    EmptySource,
    WrongSide,
    FriendlyDestination,
    UnexpectedCapture,
    MissingCapture,
    KingCapture,
    InvalidDoublePawnPush,
    InvalidEnPassant,
    InvalidCastle,
    InvalidPromotion,
}

impl Position {
    /// Applies a structurally valid move and returns an exact undo snapshot.
    ///
    /// This method handles all special-move board/state transitions, but does
    /// not prove that a move obeys piece geometry or leaves its king safe.
    pub fn make_move(&mut self, chess_move: crate::Move) -> Result<MoveUndo, MoveError> {
        use crate::MoveKind;

        let from = chess_move.from();
        let to = chess_move.to();
        let kind = chess_move.kind();
        let moved = self.piece_at(from).ok_or(MoveError::EmptySource)?;
        if moved.color() != self.side_to_move {
            return Err(MoveError::WrongSide);
        }

        let destination = self.piece_at(to);
        if destination.is_some_and(|piece| piece.color() == moved.color()) {
            return Err(MoveError::FriendlyDestination);
        }
        if destination.is_some_and(|piece| piece.kind() == PieceKind::King) {
            return Err(MoveError::KingCapture);
        }

        let mut captured = None;
        let mut placed = moved;
        let mut rook_move = None;

        match kind {
            MoveKind::Quiet => {
                if destination.is_some() {
                    return Err(MoveError::UnexpectedCapture);
                }
            }
            MoveKind::Capture => {
                let victim = destination.ok_or(MoveError::MissingCapture)?;
                captured = Some((to, victim));
            }
            MoveKind::DoublePawnPush => {
                if destination.is_some() || moved.kind() != PieceKind::Pawn {
                    return Err(MoveError::InvalidDoublePawnPush);
                }
                let expected_rank = match moved.color() {
                    Color::White => 1,
                    Color::Black => 6,
                };
                let delta = i16::from(to.index()) - i16::from(from.index());
                let expected_delta = match moved.color() {
                    Color::White => 16,
                    Color::Black => -16,
                };
                if from.rank() != expected_rank || delta != expected_delta {
                    return Err(MoveError::InvalidDoublePawnPush);
                }
                let middle_index = ((u16::from(from.index()) + u16::from(to.index())) / 2) as u8;
                let middle = Square::from_index(middle_index).expect("midpoint is on board");
                if self.piece_at(middle).is_some() {
                    return Err(MoveError::InvalidDoublePawnPush);
                }
            }
            MoveKind::EnPassant => {
                if moved.kind() != PieceKind::Pawn
                    || destination.is_some()
                    || self.en_passant_target != Some(to)
                {
                    return Err(MoveError::InvalidEnPassant);
                }
                let victim_index = match moved.color() {
                    Color::White => to.index().checked_sub(8),
                    Color::Black => to.index().checked_add(8).filter(|index| *index < 64),
                }
                .ok_or(MoveError::InvalidEnPassant)?;
                let victim_square =
                    Square::from_index(victim_index).ok_or(MoveError::InvalidEnPassant)?;
                let victim = self
                    .piece_at(victim_square)
                    .ok_or(MoveError::InvalidEnPassant)?;
                if victim.kind() != PieceKind::Pawn || victim.color() == moved.color() {
                    return Err(MoveError::InvalidEnPassant);
                }
                captured = Some((victim_square, victim));
            }
            MoveKind::KingSideCastle | MoveKind::QueenSideCastle => {
                if moved.kind() != PieceKind::King || destination.is_some() {
                    return Err(MoveError::InvalidCastle);
                }
                let layout = castle_layout(moved.color(), matches!(kind, MoveKind::KingSideCastle));
                let allowed = if matches!(kind, MoveKind::KingSideCastle) {
                    self.castling_rights.can_castle_king_side(moved.color())
                } else {
                    self.castling_rights.can_castle_queen_side(moved.color())
                };
                if from != layout.king_from || to != layout.king_to || !allowed {
                    return Err(MoveError::InvalidCastle);
                }
                for square in layout.empty_squares {
                    if self.piece_at(square).is_some() {
                        return Err(MoveError::InvalidCastle);
                    }
                }
                let rook = self
                    .piece_at(layout.rook_from)
                    .ok_or(MoveError::InvalidCastle)?;
                if rook.kind() != PieceKind::Rook || rook.color() != moved.color() {
                    return Err(MoveError::InvalidCastle);
                }
                rook_move = Some((layout.rook_from, layout.rook_to, rook));
            }
            MoveKind::Promotion(promoted) | MoveKind::PromotionCapture(promoted) => {
                if moved.kind() != PieceKind::Pawn
                    || to.rank()
                        != match moved.color() {
                            Color::White => 7,
                            Color::Black => 0,
                        }
                    || !matches!(
                        promoted,
                        PieceKind::Queen | PieceKind::Rook | PieceKind::Bishop | PieceKind::Knight
                    )
                {
                    return Err(MoveError::InvalidPromotion);
                }
                let is_capture = matches!(kind, MoveKind::PromotionCapture(_));
                if is_capture {
                    let victim = destination.ok_or(MoveError::MissingCapture)?;
                    captured = Some((to, victim));
                } else if destination.is_some() {
                    return Err(MoveError::UnexpectedCapture);
                }
                placed = Piece::new(moved.color(), promoted);
            }
        }

        let undo = MoveUndo {
            from,
            to,
            moved,
            captured,
            rook_move,
            side: self.side_to_move,
            castling: self.castling_rights,
            en_passant: self.en_passant_target,
            halfmove: self.halfmove_clock,
            fullmove: self.fullmove_number,
        };

        self.set_piece(from, None);
        self.set_piece(to, Some(placed));
        if let Some((rook_from, rook_to, rook)) = rook_move {
            self.set_piece(rook_from, None);
            self.set_piece(rook_to, Some(rook));
        }
        if let Some((captured_square, _)) = captured {
            if captured_square != to {
                self.set_piece(captured_square, None);
            }
        }

        if moved.kind() == PieceKind::King {
            self.castling_rights.revoke_color(moved.color());
        }
        if moved.kind() == PieceKind::Rook {
            self.revoke_rook_right(from);
        }
        if let Some((captured_square, victim)) = captured {
            if victim.kind() == PieceKind::Rook {
                self.revoke_rook_right(captured_square);
            }
        }

        self.side_to_move = self.side_to_move.opposite();
        self.en_passant_target = if matches!(kind, MoveKind::DoublePawnPush) {
            let target_index = match moved.color() {
                Color::White => from.index() + 8,
                Color::Black => from.index() - 8,
            };
            Square::from_index(target_index)
        } else {
            None
        };
        self.halfmove_clock = if moved.kind() == PieceKind::Pawn || captured.is_some() {
            0
        } else {
            self.halfmove_clock.saturating_add(1)
        };
        if undo.side == Color::Black {
            self.fullmove_number = self.fullmove_number.saturating_add(1);
        }
        Ok(undo)
    }

    /// Restores the exact position saved by the matching make_move call.
    pub fn unmake_move(&mut self, undo: MoveUndo) {
        self.set_piece(undo.to, None);
        self.set_piece(undo.from, Some(undo.moved));
        if let Some((square, piece)) = undo.captured {
            self.set_piece(square, Some(piece));
        }
        if let Some((rook_from, rook_to, rook)) = undo.rook_move {
            self.set_piece(rook_to, None);
            self.set_piece(rook_from, Some(rook));
        }
        self.side_to_move = undo.side;
        self.castling_rights = undo.castling;
        self.en_passant_target = undo.en_passant;
        self.halfmove_clock = undo.halfmove;
        self.fullmove_number = undo.fullmove;
    }

    fn revoke_rook_right(&mut self, square: Square) {
        match square.index() {
            0 => self.castling_rights.revoke_queen_side(Color::White),
            7 => self.castling_rights.revoke_king_side(Color::White),
            56 => self.castling_rights.revoke_queen_side(Color::Black),
            63 => self.castling_rights.revoke_king_side(Color::Black),
            _ => {}
        }
    }
}

struct CastleLayout {
    king_from: Square,
    king_to: Square,
    rook_from: Square,
    rook_to: Square,
    empty_squares: [Square; 3],
}

fn castle_layout(color: Color, king_side: bool) -> CastleLayout {
    let (king_from, king_to, rook_from, rook_to, empty_names) = match (color, king_side) {
        (Color::White, true) => ("e1", "g1", "h1", "f1", ["f1", "g1", "g1"]),
        (Color::White, false) => ("e1", "c1", "a1", "d1", ["b1", "c1", "d1"]),
        (Color::Black, true) => ("e8", "g8", "h8", "f8", ["f8", "g8", "g8"]),
        (Color::Black, false) => ("e8", "c8", "a8", "d8", ["b8", "c8", "d8"]),
    };
    let from = |name| Square::from_algebraic(name).expect("constant square");
    CastleLayout {
        king_from: from(king_from),
        king_to: from(king_to),
        rook_from: from(rook_from),
        rook_to: from(rook_to),
        empty_squares: empty_names.map(from),
    }
}

impl Default for Position {
    fn default() -> Self {
        Self::empty()
    }
}

#[cfg(test)]
mod move_tests {
    use super::*;
    use crate::{Move, MoveKind};

    fn sq(value: &str) -> Square {
        Square::from_algebraic(value).unwrap()
    }

    fn round_trip(fen: &str, from: &str, to: &str, kind: MoveKind) {
        let mut position = Position::from_fen(fen).unwrap();
        let original = position.clone();
        let undo = position
            .make_move(Move::new(sq(from), sq(to), kind))
            .unwrap();
        position.unmake_move(undo);
        assert_eq!(position, original);
    }

    #[test]
    fn quiet_and_double_push_round_trip() {
        round_trip(
            "4k3/8/8/8/8/8/4P3/4K3 w - - 0 1",
            "e2",
            "e3",
            MoveKind::Quiet,
        );
        round_trip(
            "4k3/8/8/8/8/8/4P3/4K3 w - - 0 1",
            "e2",
            "e4",
            MoveKind::DoublePawnPush,
        );
    }

    #[test]
    fn capture_round_trip() {
        round_trip(
            "4k3/8/8/8/8/8/4p3/4R1K1 w - - 0 1",
            "e1",
            "e2",
            MoveKind::Capture,
        );
    }

    #[test]
    fn en_passant_round_trip() {
        round_trip(
            "4k3/8/8/3pP3/8/8/8/4K3 w - d6 0 1",
            "e5",
            "d6",
            MoveKind::EnPassant,
        );
    }

    #[test]
    fn both_castles_round_trip() {
        round_trip(
            "4k3/8/8/8/8/8/8/R3K2R w KQ - 0 1",
            "e1",
            "g1",
            MoveKind::KingSideCastle,
        );
        round_trip(
            "4k3/8/8/8/8/8/8/R3K2R w KQ - 0 1",
            "e1",
            "c1",
            MoveKind::QueenSideCastle,
        );
    }

    #[test]
    fn promotions_round_trip() {
        round_trip(
            "4k3/P7/8/8/8/8/8/4K3 w - - 0 1",
            "a7",
            "a8",
            MoveKind::Promotion(PieceKind::Queen),
        );
        round_trip(
            "1r2k3/P7/8/8/8/8/8/4K3 w - - 0 1",
            "a7",
            "b8",
            MoveKind::PromotionCapture(PieceKind::Knight),
        );
    }

    #[test]
    fn rook_moves_and_rook_captures_revoke_rights_and_undo_restores_them() {
        let mut position = Position::from_fen("r3k2r/8/8/8/8/8/8/R3K2R w KQkq - 0 1").unwrap();
        let original = position.clone();
        let undo = position
            .make_move(Move::new(sq("h1"), sq("h2"), MoveKind::Quiet))
            .unwrap();
        assert!(
            !position
                .castling_rights()
                .can_castle_king_side(Color::White)
        );
        position.unmake_move(undo);
        assert_eq!(position, original);

        let mut position = Position::from_fen("r3k2r/8/8/8/8/8/7R/4K3 w kq - 0 1").unwrap();
        let undo = position
            .make_move(Move::new(sq("h2"), sq("h8"), MoveKind::Capture))
            .unwrap();
        assert!(
            !position
                .castling_rights()
                .can_castle_king_side(Color::Black)
        );
        position.unmake_move(undo);
        assert!(
            position
                .castling_rights()
                .can_castle_king_side(Color::Black)
        );
    }

    #[test]
    fn invalid_double_push_is_rejected_without_mutation() {
        let mut position = Position::from_fen("4k3/8/8/8/4P3/8/8/4K3 w - - 0 1").unwrap();
        let original = position.clone();
        assert_eq!(
            position.make_move(Move::new(sq("e4"), sq("e6"), MoveKind::DoublePawnPush)),
            Err(MoveError::InvalidDoublePawnPush)
        );
        assert_eq!(position, original);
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
    fn finds_kings_and_reports_check_state() {
        let position = Position::from_fen("4k3/8/8/8/8/8/4R3/4K3 w - - 0 1").unwrap();
        assert_eq!(
            position.king_square(Color::White),
            Square::from_algebraic("e1").ok()
        );
        assert_eq!(
            position.king_square(Color::Black),
            Square::from_algebraic("e8").ok()
        );
        assert_eq!(position.is_in_check(Color::Black), Some(true));
        assert_eq!(position.is_in_check(Color::White), Some(false));
        assert_eq!(Position::empty().is_in_check(Color::White), None);
    }

    #[test]
    fn rejects_unknown_castling_bits() {
        assert!(CastlingRights::new(0b1_0000).is_none());
    }
}
