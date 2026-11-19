//! Iterative-deepening negamax search with alpha-beta pruning.
//!
//! This is the first real search baseline. It prioritizes correctness and
//! transparent behavior; transposition tables and advanced ordering come later.

use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use cwf_core::{
    Move, MoveGenerationError, MoveKind, PieceKind, Position, generate_legal_moves,
    has_insufficient_material,
};
use cwf_eval::evaluate_for_side_to_move;

const MATE_SCORE: i32 = 30_000;
const INFINITY: i32 = 32_000;
const MAX_QUIESCENCE_PLY: u8 = 8;

/// Search limits supported by the engine API.
#[derive(Clone, Copy, Debug)]
pub struct SearchLimits {
    pub max_depth: u8,
    pub move_time: Option<Duration>,
}

impl Default for SearchLimits {
    fn default() -> Self {
        Self {
            max_depth: 4,
            move_time: None,
        }
    }
}

/// Search result for the last fully completed iterative-deepening iteration.
#[derive(Clone, Debug)]
pub struct SearchResult {
    pub best_move: Option<Move>,
    pub score_cp: i32,
    pub completed_depth: u8,
    pub nodes: u64,
    pub elapsed: Duration,
}

struct SearchContext<'a> {
    stop: &'a AtomicBool,
    started: Instant,
    deadline: Option<Instant>,
    nodes: u64,
}

impl SearchContext<'_> {
    fn should_stop(&self) -> bool {
        self.stop.load(Ordering::Relaxed)
            || self
                .deadline
                .is_some_and(|deadline| Instant::now() >= deadline)
    }
}

/// Searches up to the requested depth, retaining the last completed result if stopped.
pub fn search(
    position: &Position,
    limits: SearchLimits,
    stop: &AtomicBool,
) -> Result<SearchResult, MoveGenerationError> {
    let started = Instant::now();
    let deadline = limits.move_time.map(|duration| started + duration);
    let mut context = SearchContext {
        stop,
        started,
        deadline,
        nodes: 0,
    };
    let mut result = SearchResult {
        best_move: generate_legal_moves(position)?.into_iter().next(),
        score_cp: evaluate_for_side_to_move(position),
        completed_depth: 0,
        nodes: 0,
        elapsed: Duration::ZERO,
    };

    for depth in 1..=limits.max_depth.max(1) {
        if context.should_stop() {
            break;
        }
        let mut working = position.clone();
        let iteration = negamax(&mut working, depth, 0, -INFINITY, INFINITY, &mut context);
        let Some((score, best_move)) = iteration else {
            break;
        };
        result.best_move = best_move;
        result.score_cp = score;
        result.completed_depth = depth;
        result.nodes = context.nodes;
        result.elapsed = context.started.elapsed();
        if score.abs() >= MATE_SCORE - 100 {
            break;
        }
    }

    result.nodes = context.nodes;
    result.elapsed = context.started.elapsed();
    Ok(result)
}

fn negamax(
    position: &mut Position,
    depth: u8,
    ply: u8,
    mut alpha: i32,
    beta: i32,
    context: &mut SearchContext<'_>,
) -> Option<(i32, Option<Move>)> {
    if context.should_stop() {
        return None;
    }
    context.nodes = context.nodes.saturating_add(1);

    let mut moves = generate_legal_moves(position).ok()?;
    if moves.is_empty() {
        return Some((
            if position.is_in_check(position.side_to_move()) == Some(true) {
                -MATE_SCORE + i32::from(ply)
            } else {
                0
            },
            None,
        ));
    }
    if position.halfmove_clock() >= 150 || has_insufficient_material(position) {
        return Some((0, None));
    }

    if depth == 0 {
        return quiescence(position, ply, alpha, beta, context).map(|score| (score, None));
    }
    order_moves(position, &mut moves);

    let mut best_score = -INFINITY;
    let mut best_move = None;
    for chess_move in moves {
        if context.should_stop() {
            return None;
        }
        let mut child = position.clone();
        if child.make_move(chess_move).is_err() {
            continue;
        }
        let Some((child_score, _)) = negamax(
            &mut child,
            depth - 1,
            ply.saturating_add(1),
            -beta,
            -alpha,
            context,
        ) else {
            return None;
        };
        let score = -child_score;
        if score > best_score {
            best_score = score;
            best_move = Some(chess_move);
        }
        alpha = alpha.max(score);
        if alpha >= beta {
            break;
        }
    }
    Some((best_score, best_move))
}

fn quiescence(
    position: &mut Position,
    ply: u8,
    mut alpha: i32,
    beta: i32,
    context: &mut SearchContext<'_>,
) -> Option<i32> {
    if context.should_stop() {
        return None;
    }
    context.nodes = context.nodes.saturating_add(1);

    let in_check = position.is_in_check(position.side_to_move()) == Some(true);
    let mut moves = generate_legal_moves(position).ok()?;
    if moves.is_empty() {
        return Some(if in_check {
            -MATE_SCORE + i32::from(ply)
        } else {
            0
        });
    }
    if position.halfmove_clock() >= 150 || has_insufficient_material(position) {
        return Some(0);
    }

    let stand_pat = evaluate_for_side_to_move(position);
    if ply >= MAX_QUIESCENCE_PLY {
        return Some(stand_pat);
    }
    if !in_check {
        if stand_pat >= beta {
            return Some(beta);
        }
        alpha = alpha.max(stand_pat);
        moves.retain(|chess_move| {
            matches!(
                chess_move.kind(),
                MoveKind::Capture
                    | MoveKind::EnPassant
                    | MoveKind::Promotion(_)
                    | MoveKind::PromotionCapture(_)
            )
        });
    }
    order_moves(position, &mut moves);

    for chess_move in moves {
        if context.should_stop() {
            return None;
        }
        let mut child = position.clone();
        if child.make_move(chess_move).is_err() {
            continue;
        }
        let score = -quiescence(&mut child, ply.saturating_add(1), -beta, -alpha, context)?;
        if score >= beta {
            return Some(beta);
        }
        alpha = alpha.max(score);
    }
    Some(alpha)
}

fn order_moves(position: &Position, moves: &mut [Move]) {
    moves.sort_by_key(|chess_move| -move_order_score(position, *chess_move));
}

fn move_order_score(position: &Position, chess_move: Move) -> i32 {
    let captured = if chess_move.kind() == MoveKind::EnPassant {
        100
    } else {
        position
            .piece_at(chess_move.to())
            .map(|piece| piece_value(piece.kind()))
            .unwrap_or(0)
    };
    let promotion = match chess_move.kind() {
        MoveKind::Promotion(kind) | MoveKind::PromotionCapture(kind) => piece_value(kind),
        _ => 0,
    };
    captured * 10 + promotion
}

const fn piece_value(kind: PieceKind) -> i32 {
    match kind {
        PieceKind::Pawn => 100,
        PieceKind::Knight => 320,
        PieceKind::Bishop => 330,
        PieceKind::Rook => 500,
        PieceKind::Queen => 900,
        PieceKind::King => 20_000,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use cwf_core::{GameStatus, game_status};

    #[test]
    fn finds_mate_in_one() {
        let position = Position::from_fen("7k/8/5KQ1/8/8/8/8/8 w - - 0 1").unwrap();
        let result = search(
            &position,
            SearchLimits {
                max_depth: 3,
                move_time: None,
            },
            &AtomicBool::new(false),
        )
        .unwrap();
        let mut after = position.clone();
        after.make_move(result.best_move.unwrap()).unwrap();
        assert_eq!(
            game_status(&after),
            Ok(GameStatus::Checkmate {
                winner: cwf_core::Color::White
            })
        );
    }

    #[test]
    fn returns_legal_move_and_completes_requested_depth() {
        let position = Position::startpos();
        let result = search(
            &position,
            SearchLimits {
                max_depth: 2,
                move_time: None,
            },
            &AtomicBool::new(false),
        )
        .unwrap();
        assert!(
            generate_legal_moves(&position)
                .unwrap()
                .contains(&result.best_move.unwrap())
        );
        assert_eq!(result.completed_depth, 2);
        assert!(result.nodes > 0);
    }

    #[test]
    fn stop_flag_preserves_a_legal_fallback_move() {
        let position = Position::startpos();
        let result = search(
            &position,
            SearchLimits {
                max_depth: 8,
                move_time: None,
            },
            &AtomicBool::new(true),
        )
        .unwrap();
        assert!(
            generate_legal_moves(&position)
                .unwrap()
                .contains(&result.best_move.unwrap())
        );
        assert_eq!(result.completed_depth, 0);
    }
}
