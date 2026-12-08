//! Deterministic Zobrist-style position hashing.
//!
//! Keys are derived from stable feature indices with SplitMix64. This avoids
//! runtime randomness and external dependencies while retaining the XOR
//! composition used by Zobrist hashing. Move clocks are intentionally excluded.

use crate::{Color, Move, MoveKind, PieceKind, Position, Square};

const PIECE_FEATURES: u64 = 12 * 64;
const CASTLING_BASE: u64 = PIECE_FEATURES;
const EN_PASSANT_BASE: u64 = CASTLING_BASE + 4;
const SIDE_TO_MOVE_FEATURE: u64 = EN_PASSANT_BASE + 8;
const SEED: u64 = 0x4357_4645_4e47_494e;

/// Returns a deterministic hash of the position's repetition-relevant state.
pub(crate) fn hash_position(position: &Position) -> u64 {
    let mut hash = 0_u64;
    for index in 0..Square::COUNT {
        let square = Square::from_index(index as u8).expect("board index is valid");
        if let Some(piece) = position.piece_at(square) {
            let color = match piece.color() {
                Color::White => 0,
                Color::Black => 1,
            };
            let kind = match piece.kind() {
                PieceKind::Pawn => 0,
                PieceKind::Knight => 1,
                PieceKind::Bishop => 2,
                PieceKind::Rook => 3,
                PieceKind::Queen => 4,
                PieceKind::King => 5,
            };
            let feature = (color * 6 + kind) * 64 + u64::from(square.index());
            hash ^= feature_key(feature);
        }
    }

    for right in 0..4 {
        if position.castling_rights().bits() & (1 << right) != 0 {
            hash ^= feature_key(CASTLING_BASE + right);
        }
    }
    if let Some(target) = position.en_passant_target()
        && has_legal_en_passant_capture(position, target)
    {
        hash ^= feature_key(EN_PASSANT_BASE + u64::from(target.file()));
    }
    if position.side_to_move() == Color::Black {
        hash ^= feature_key(SIDE_TO_MOVE_FEATURE);
    }
    hash
}

/// An en-passant target changes the legal move set only when the side to move
/// has at least one en-passant capture that does not expose its king.
fn has_legal_en_passant_capture(position: &Position, target: Square) -> bool {
    let side = position.side_to_move();
    let source_rank = match side {
        Color::White => target.rank().checked_sub(1),
        Color::Black => target.rank().checked_add(1).filter(|rank| *rank < 8),
    };
    let Some(source_rank) = source_rank else {
        return false;
    };

    let candidate_files = [
        target.file().checked_sub(1),
        target.file().checked_add(1).filter(|file| *file < 8),
    ];
    for file in candidate_files.into_iter().flatten() {
        let Some(from) = Square::from_index(source_rank * 8 + file) else {
            continue;
        };
        if !matches!(
            position.piece_at(from),
            Some(piece) if piece.color() == side && piece.kind() == PieceKind::Pawn
        ) {
            continue;
        }

        let mut after = position.clone();
        let chess_move = Move::new(from, target, MoveKind::EnPassant);
        if after.make_move(chess_move).is_ok() && after.is_in_check(side) == Some(false) {
            return true;
        }
    }
    false
}

fn feature_key(feature: u64) -> u64 {
    splitmix64(SEED.wrapping_add(feature.wrapping_mul(0x9e37_79b9_7f4a_7c15)))
}

fn splitmix64(mut value: u64) -> u64 {
    value = value.wrapping_add(0x9e37_79b9_7f4a_7c15);
    value = (value ^ (value >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    value = (value ^ (value >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    value ^ (value >> 31)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Move, MoveKind};

    fn sq(value: &str) -> Square {
        Square::from_algebraic(value).unwrap()
    }

    #[test]
    fn same_position_has_same_hash_and_clocks_are_ignored() {
        let first = Position::startpos();
        let mut second = first.clone();
        second.set_halfmove_clock(42);
        second.set_fullmove_number(27);
        assert_eq!(hash_position(&first), hash_position(&second));
    }

    #[test]
    fn move_changes_hash_and_unmake_restores_it() {
        let mut position = Position::startpos();
        let original = hash_position(&position);
        let undo = position
            .make_move(Move::new(sq("e2"), sq("e4"), MoveKind::DoublePawnPush))
            .unwrap();
        assert_ne!(hash_position(&position), original);
        position.unmake_move(undo);
        assert_eq!(hash_position(&position), original);
    }

    #[test]
    fn side_castling_and_legal_en_passant_state_affect_hash() {
        let position = Position::from_fen("r3k2r/8/8/8/8/8/8/R3K2R w KQkq - 0 1").unwrap();
        let side = Position::from_fen("r3k2r/8/8/8/8/8/8/R3K2R b KQkq - 0 1").unwrap();
        let rights = Position::from_fen("r3k2r/8/8/8/8/8/8/R3K2R w KQ - 0 1").unwrap();
        let no_ep = Position::from_fen("r3k2r/8/8/3pP3/8/8/8/R3K2R w KQkq - 0 1").unwrap();
        let ep = Position::from_fen("r3k2r/8/8/3pP3/8/8/8/R3K2R w KQkq d6 0 1").unwrap();
        assert_ne!(hash_position(&position), hash_position(&side));
        assert_ne!(hash_position(&position), hash_position(&rights));
        assert_ne!(hash_position(&no_ep), hash_position(&ep));
    }

    #[test]
    fn irrelevant_en_passant_target_does_not_change_repetition_hash() {
        let without_target =
            Position::from_fen("4k3/8/8/3p4/8/8/8/4K3 w - - 0 1").unwrap();
        let with_target =
            Position::from_fen("4k3/8/8/3p4/8/8/8/4K3 w - d6 0 1").unwrap();
        assert_eq!(hash_position(&without_target), hash_position(&with_target));
    }

    #[test]
    fn pinned_en_passant_capture_does_not_change_repetition_hash() {
        let without_target =
            Position::from_fen("4r1k1/8/8/3pP3/8/8/8/4K3 w - - 0 1").unwrap();
        let with_target =
            Position::from_fen("4r1k1/8/8/3pP3/8/8/8/4K3 w - d6 0 1").unwrap();
        assert_eq!(hash_position(&without_target), hash_position(&with_target));
    }
}
