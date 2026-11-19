//! Foundational chess types and position state for CWF Engine.
//!
//! This crate intentionally contains no search, evaluation, or protocol code.

mod attacks;
mod bitboard;
mod chess_move;
mod fen;
mod game_history;
mod game_status;
mod movegen;
mod piece;
mod position;
mod square;
mod zobrist;

pub use attacks::is_square_attacked;
pub use bitboard::Bitboard;
pub use chess_move::{Move, MoveKind};
pub use fen::FenError;
pub use game_history::GameHistory;
pub use game_status::{
    GameStatus, can_claim_fifty_move_draw, can_claim_threefold_repetition, game_status,
    game_status_with_history, has_insufficient_material,
};
pub use movegen::{MoveGenerationError, generate_legal_moves, perft, perft_divide};
pub use piece::{Color, Piece, PieceKind};
pub use position::{CastlingRights, MoveError, MoveUndo, Position};
pub use square::{Square, SquareParseError};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn public_types_can_be_constructed_together() {
        let mut position = Position::empty();
        let e2 = Square::from_algebraic("e2").unwrap();
        let e4 = Square::from_algebraic("e4").unwrap();
        let pawn = Piece::new(Color::White, PieceKind::Pawn);

        position.set_piece(e2, Some(pawn));
        let chess_move = Move::new(e2, e4, MoveKind::Quiet);

        assert_eq!(position.piece_at(e2), Some(pawn));
        assert_eq!(chess_move.from(), e2);
        assert_eq!(chess_move.to(), e4);
    }
}
