//! Legal move generation and perft validation for CWF Engine.
//!
//! Pseudo-legal moves are generated from piece geometry, then filtered by
//! applying each move and checking that the moving side's king is safe.

use crate::{Color, Move, MoveKind, Piece, PieceKind, Position, Square};

/// Returned when legal move generation cannot evaluate a position.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum MoveGenerationError {
    MissingKing(Color),
}

/// Generates every legal move for the side to move.
pub fn generate_legal_moves(position: &Position) -> Result<Vec<Move>, MoveGenerationError> {
    let moving_side = position.side_to_move();
    if position.king_square(moving_side).is_none() {
        return Err(MoveGenerationError::MissingKing(moving_side));
    }

    let mut candidates = Vec::with_capacity(64);
    for index in 0_u8..64 {
        let from = Square::from_index(index).expect("board index");
        let Some(piece) = position.piece_at(from) else {
            continue;
        };
        if piece.color() == moving_side {
            generate_piece_moves(position, from, piece, &mut candidates);
        }
    }

    let mut legal = Vec::with_capacity(candidates.len());
    for chess_move in candidates {
        let mut next = position.clone();
        if next.make_move(chess_move).is_err() {
            continue;
        }
        if next.is_in_check(moving_side) == Some(false) {
            legal.push(chess_move);
        }
    }
    Ok(legal)
}

fn generate_piece_moves(position: &Position, from: Square, piece: Piece, moves: &mut Vec<Move>) {
    match piece.kind() {
        PieceKind::Pawn => generate_pawn_moves(position, from, piece.color(), moves),
        PieceKind::Knight => {
            for (df, dr) in [
                (1, 2),
                (2, 1),
                (2, -1),
                (1, -2),
                (-1, -2),
                (-2, -1),
                (-2, 1),
                (-1, 2),
            ] {
                add_step(position, from, df, dr, moves);
            }
        }
        PieceKind::Bishop => {
            generate_sliding(position, from, &[(1, 1), (1, -1), (-1, 1), (-1, -1)], moves)
        }
        PieceKind::Rook => {
            generate_sliding(position, from, &[(1, 0), (-1, 0), (0, 1), (0, -1)], moves)
        }
        PieceKind::Queen => generate_sliding(
            position,
            from,
            &[
                (1, 1),
                (1, -1),
                (-1, 1),
                (-1, -1),
                (1, 0),
                (-1, 0),
                (0, 1),
                (0, -1),
            ],
            moves,
        ),
        PieceKind::King => {
            for df in -1..=1 {
                for dr in -1..=1 {
                    if df != 0 || dr != 0 {
                        add_step(position, from, df, dr, moves);
                    }
                }
            }
            generate_castles(position, from, piece.color(), moves);
        }
    }
}

fn generate_pawn_moves(position: &Position, from: Square, color: Color, moves: &mut Vec<Move>) {
    let direction: i16 = if color == Color::White { 1 } else { -1 };
    let start_rank = if color == Color::White { 1 } else { 6 };
    let promotion_rank = if color == Color::White { 7 } else { 0 };

    if let Some(one) = offset_square(from, 0, direction) {
        if position.piece_at(one).is_none() {
            add_pawn_move(from, one, false, promotion_rank, moves);
            if from.rank() == start_rank {
                if let Some(two) = offset_square(from, 0, direction * 2) {
                    if position.piece_at(two).is_none() {
                        moves.push(Move::new(from, two, MoveKind::DoublePawnPush));
                    }
                }
            }
        }
    }

    for df in [-1, 1] {
        let Some(to) = offset_square(from, df, direction) else {
            continue;
        };
        if let Some(target) = position.piece_at(to) {
            if target.color() != color && target.kind() != PieceKind::King {
                add_pawn_move(from, to, true, promotion_rank, moves);
            }
        } else if position.en_passant_target() == Some(to) {
            moves.push(Move::new(from, to, MoveKind::EnPassant));
        }
    }
}

fn add_pawn_move(
    from: Square,
    to: Square,
    capture: bool,
    promotion_rank: u8,
    moves: &mut Vec<Move>,
) {
    if to.rank() == promotion_rank {
        for promoted in [
            PieceKind::Queen,
            PieceKind::Rook,
            PieceKind::Bishop,
            PieceKind::Knight,
        ] {
            let kind = if capture {
                MoveKind::PromotionCapture(promoted)
            } else {
                MoveKind::Promotion(promoted)
            };
            moves.push(Move::new(from, to, kind));
        }
    } else {
        moves.push(Move::new(
            from,
            to,
            if capture {
                MoveKind::Capture
            } else {
                MoveKind::Quiet
            },
        ));
    }
}

fn add_step(position: &Position, from: Square, df: i16, dr: i16, moves: &mut Vec<Move>) {
    let Some(to) = offset_square(from, df, dr) else {
        return;
    };
    let Some(piece) = position.piece_at(from) else {
        return;
    };
    match position.piece_at(to) {
        Some(target) if target.color() == piece.color() || target.kind() == PieceKind::King => {}
        Some(_) => moves.push(Move::new(from, to, MoveKind::Capture)),
        None => moves.push(Move::new(from, to, MoveKind::Quiet)),
    }
}

fn generate_sliding(
    position: &Position,
    from: Square,
    directions: &[(i16, i16)],
    moves: &mut Vec<Move>,
) {
    let Some(piece) = position.piece_at(from) else {
        return;
    };
    for &(df, dr) in directions {
        let mut distance = 1_i16;
        while let Some(to) = offset_square(from, df * distance, dr * distance) {
            match position.piece_at(to) {
                Some(target) if target.color() == piece.color() => break,
                Some(target) => {
                    if target.kind() != PieceKind::King {
                        moves.push(Move::new(from, to, MoveKind::Capture));
                    }
                    break;
                }
                None => moves.push(Move::new(from, to, MoveKind::Quiet)),
            }
            distance += 1;
        }
    }
}

fn generate_castles(position: &Position, from: Square, color: Color, moves: &mut Vec<Move>) {
    let (home, king_side, queen_side) = match color {
        Color::White => ("e1", ("g1", "f1", "h1"), ("c1", "d1", "a1")),
        Color::Black => ("e8", ("g8", "f8", "h8"), ("c8", "d8", "a8")),
    };
    let home = Square::from_algebraic(home).expect("constant square");
    if from != home || position.is_in_check(color) != Some(false) {
        return;
    }

    let rights = position.castling_rights();
    let opponent = color.opposite();
    if rights.can_castle_king_side(color) {
        let (king_to, transit, rook_name) = king_side;
        let transit = Square::from_algebraic(transit).expect("constant square");
        let king_to = Square::from_algebraic(king_to).expect("constant square");
        let rook = Square::from_algebraic(rook_name).expect("constant square");
        if position.piece_at(transit).is_none()
            && position.piece_at(king_to).is_none()
            && position
                .piece_at(rook)
                .is_some_and(|p| p.color() == color && p.kind() == PieceKind::Rook)
            && !crate::is_square_attacked(position, transit, opponent)
            && !crate::is_square_attacked(position, king_to, opponent)
        {
            moves.push(Move::new(from, king_to, MoveKind::KingSideCastle));
        }
    }
    if rights.can_castle_queen_side(color) {
        let (king_to, transit, rook_name) = queen_side;
        let king_to = Square::from_algebraic(king_to).expect("constant square");
        let transit = Square::from_algebraic(transit).expect("constant square");
        let b_file = Square::from_algebraic(if color == Color::White { "b1" } else { "b8" })
            .expect("constant square");
        let rook = Square::from_algebraic(rook_name).expect("constant square");
        if position.piece_at(b_file).is_none()
            && position.piece_at(transit).is_none()
            && position.piece_at(king_to).is_none()
            && position
                .piece_at(rook)
                .is_some_and(|p| p.color() == color && p.kind() == PieceKind::Rook)
            && !crate::is_square_attacked(position, transit, opponent)
            && !crate::is_square_attacked(position, king_to, opponent)
        {
            moves.push(Move::new(from, king_to, MoveKind::QueenSideCastle));
        }
    }
}

fn offset_square(from: Square, df: i16, dr: i16) -> Option<Square> {
    let file = i16::from(from.file()) + df;
    let rank = i16::from(from.rank()) + dr;
    if !(0..8).contains(&file) || !(0..8).contains(&rank) {
        return None;
    }
    Square::from_index((rank * 8 + file) as u8)
}

/// Counts all leaf nodes reachable at the requested ply depth.
pub fn perft(position: &mut Position, depth: u8) -> u64 {
    if depth == 0 {
        return 1;
    }
    let Ok(moves) = generate_legal_moves(position) else {
        return 0;
    };
    let mut nodes = 0_u64;
    for chess_move in moves {
        let Ok(undo) = position.make_move(chess_move) else {
            continue;
        };
        nodes = nodes.saturating_add(perft(position, depth - 1));
        position.unmake_move(undo);
    }
    nodes
}

/// Returns each legal root move and its descendant node count.
pub fn perft_divide(position: &mut Position, depth: u8) -> Vec<(Move, u64)> {
    if depth == 0 {
        return Vec::new();
    }
    let Ok(moves) = generate_legal_moves(position) else {
        return Vec::new();
    };
    let mut result = Vec::with_capacity(moves.len());
    for chess_move in moves {
        let Ok(undo) = position.make_move(chess_move) else {
            continue;
        };
        let nodes = perft(position, depth - 1);
        position.unmake_move(undo);
        result.push((chess_move, nodes));
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn start_position_perft_reference_counts() {
        let mut position = Position::startpos();
        let original = position.clone();
        assert_eq!(perft(&mut position, 1), 20);
        assert_eq!(perft(&mut position, 2), 400);
        assert_eq!(perft(&mut position, 3), 8_902);
        assert_eq!(perft(&mut position, 4), 197_281);
        assert_eq!(position, original);
    }

    #[test]
    fn kiwipete_perft_reference_counts() {
        let mut position = Position::from_fen(
            "r3k2r/p1ppqpb1/bn2pnp1/2pPp3/1p2P3/2N2N2/PPQBBPPP/R3K2R w KQkq - 0 1",
        )
        .unwrap();
        let original = position.clone();
        assert_eq!(perft(&mut position, 1), 48);
        assert_eq!(perft(&mut position, 2), 2_039);
        assert_eq!(perft(&mut position, 3), 97_862);
        assert_eq!(position, original);
    }

    #[test]
    fn rejects_positions_without_moving_king() {
        let position = Position::empty();
        assert_eq!(
            generate_legal_moves(&position),
            Err(MoveGenerationError::MissingKing(Color::White))
        );
    }

    #[test]
    fn pinned_piece_cannot_leave_king_in_check() {
        let position = Position::from_fen("k3r3/8/8/8/8/8/4R3/4K3 w - - 0 1").unwrap();
        let moves = generate_legal_moves(&position).unwrap();
        let e2 = Square::from_algebraic("e2").unwrap();
        assert!(
            moves
                .iter()
                .all(|m| m.from() != e2 || m.to().file() == e2.file())
        );
    }

    #[test]
    fn king_cannot_castle_through_attacked_square() {
        let position = Position::from_fen("4kr2/8/8/8/8/8/8/4K2R w K - 0 1").unwrap();
        let moves = generate_legal_moves(&position).unwrap();
        assert!(!moves.iter().any(|m| m.kind() == MoveKind::KingSideCastle));
    }

    #[test]
    fn generates_en_passant_and_all_promotion_choices() {
        let ep = Position::from_fen("4k3/8/8/3pP3/8/8/8/4K3 w - d6 0 1").unwrap();
        let ep_moves = generate_legal_moves(&ep).unwrap();
        assert!(
            ep_moves
                .iter()
                .any(|m| m.from() == Square::from_algebraic("e5").unwrap()
                    && m.to() == Square::from_algebraic("d6").unwrap()
                    && m.kind() == MoveKind::EnPassant)
        );

        let promotion = Position::from_fen("4k3/P7/8/8/8/8/8/4K3 w - - 0 1").unwrap();
        let promotions: Vec<PieceKind> = generate_legal_moves(&promotion)
            .unwrap()
            .into_iter()
            .filter_map(|m| match m.kind() {
                MoveKind::Promotion(kind) => Some(kind),
                _ => None,
            })
            .collect();
        assert_eq!(
            promotions,
            vec![
                PieceKind::Queen,
                PieceKind::Rook,
                PieceKind::Bishop,
                PieceKind::Knight
            ]
        );
    }

    #[test]
    fn detects_checkmate_and_stalemate_as_no_legal_moves() {
        let checkmate = Position::from_fen("7k/6Q1/5K2/8/8/8/8/8 b - - 0 1").unwrap();
        assert!(generate_legal_moves(&checkmate).unwrap().is_empty());

        let stalemate = Position::from_fen("7k/5Q2/6K1/8/8/8/8/8 b - - 0 1").unwrap();
        assert!(generate_legal_moves(&stalemate).unwrap().is_empty());
    }
}
