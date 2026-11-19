//! Iterative-deepening negamax search with alpha-beta and principal variation search.
//!
//! The implementation combines a bounded transposition table, tactical move
//! ordering, killer/history heuristics, and bounded quiescence search.

use std::collections::HashMap;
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
const MAX_TT_ENTRIES: usize = 65_536;
const HALF_MOVE_KEY_FACTOR: u64 = 0x9e37_79b9_7f4a_7c15;
const MAX_SEARCH_PLY: usize = 128;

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
    transpositions: HashMap<u64, TranspositionEntry>,
    killers: [[Option<Move>; 2]; MAX_SEARCH_PLY],
    history: [[i32; 4096]; 2],
    repetition_history: Vec<u64>,
    repetition_aware: bool,
    repetition_context_key: u64,
}

#[derive(Clone, Copy)]
struct TranspositionEntry {
    depth: u8,
    score: i32,
    bound: Bound,
    best_move: Option<Move>,
}

#[derive(Clone, Copy, Eq, PartialEq)]
enum Bound {
    Exact,
    Lower,
    Upper,
}

impl SearchContext<'_> {
    fn push_repetition(&mut self, hash: u64) {
        self.repetition_history.push(hash);
        self.repetition_context_key = self
            .repetition_context_key
            .wrapping_add(repetition_history_salt(hash));
    }

    fn pop_repetition(&mut self) {
        if let Some(hash) = self.repetition_history.pop() {
            self.repetition_context_key = self
                .repetition_context_key
                .wrapping_sub(repetition_history_salt(hash));
        }
    }

    fn transposition_key(&self, position: &Position) -> u64 {
        let key = transposition_key(position);
        if self.repetition_aware {
            key ^ self.repetition_context_key
        } else {
            key
        }
    }

    fn should_stop(&self) -> bool {
        self.stop.load(Ordering::Relaxed)
            || self
                .deadline
                .is_some_and(|deadline| Instant::now() >= deadline)
    }
}

/// Searches without prior game-history context.
pub fn search(
    position: &Position,
    limits: SearchLimits,
    stop: &AtomicBool,
) -> Result<SearchResult, MoveGenerationError> {
    search_internal(position, limits, stop, &[], false)
}

/// Searches with hashes of positions that occurred before the root position.
/// The transposition key includes a repetition-history signature so cached scores
/// are not reused across paths with different repetition possibilities.
pub fn search_with_history(
    position: &Position,
    limits: SearchLimits,
    stop: &AtomicBool,
    previous_positions: &[u64],
) -> Result<SearchResult, MoveGenerationError> {
    search_internal(position, limits, stop, previous_positions, true)
}

fn search_internal(
    position: &Position,
    limits: SearchLimits,
    stop: &AtomicBool,
    previous_positions: &[u64],
    repetition_aware: bool,
) -> Result<SearchResult, MoveGenerationError> {
    let started = Instant::now();
    let deadline = limits.move_time.map(|duration| started + duration);
    let mut repetition_history = previous_positions.to_vec();
    repetition_history.push(position.zobrist_hash());
    let repetition_context_key = repetition_context_key(&repetition_history);
    let mut context = SearchContext {
        stop,
        started,
        deadline,
        nodes: 0,
        transpositions: HashMap::new(),
        killers: [[None; 2]; MAX_SEARCH_PLY],
        history: [[0; 4096]; 2],
        repetition_history,
        repetition_aware,
        repetition_context_key,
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

fn is_threefold_repetition(position: &Position, history: &[u64]) -> bool {
    let hash = position.zobrist_hash();
    history
        .iter()
        .filter(|candidate| **candidate == hash)
        .count()
        >= 3
}

fn repetition_history_salt(hash: u64) -> u64 {
    let mut value = hash.wrapping_add(0x9e37_79b9_7f4a_7c15);
    value = (value ^ (value >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    value = (value ^ (value >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    value ^ (value >> 31)
}

fn repetition_context_key(history: &[u64]) -> u64 {
    history.iter().fold(0_u64, |key, hash| {
        key.wrapping_add(repetition_history_salt(*hash))
    })
}

fn transposition_key(position: &Position) -> u64 {
    // The 75-move rule depends on this clock, so include it in the search key
    // even though the core position hash intentionally excludes move clocks.
    position.zobrist_hash()
        ^ u64::from(position.halfmove_clock()).wrapping_mul(HALF_MOVE_KEY_FACTOR)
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

    if context.repetition_aware
        && ply > 0
        && is_threefold_repetition(position, &context.repetition_history)
    {
        return Some((0, None));
    }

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

    let original_alpha = alpha;
    let key = context.transposition_key(position);
    let cached = context.transpositions.get(&key).copied();
    if let Some(entry) = cached.filter(|entry| entry.depth >= depth) {
        let score = score_from_table(entry.score, ply);
        match entry.bound {
            Bound::Exact => return Some((score, entry.best_move)),
            Bound::Lower if score >= beta => return Some((score, entry.best_move)),
            Bound::Upper if score <= alpha => return Some((score, entry.best_move)),
            _ => {}
        }
    }
    let table_move = cached.and_then(|entry| entry.best_move);
    order_moves_with_heuristics(position, &mut moves, context, ply);
    if let Some(best) = table_move {
        if let Some(index) = moves.iter().position(|candidate| *candidate == best) {
            moves.swap(0, index);
        }
    }

    let mut best_score = -INFINITY;
    let mut best_move = None;
    for (move_index, chess_move) in moves.into_iter().enumerate() {
        if context.should_stop() {
            return None;
        }
        let mut child = position.clone();
        if child.make_move(chess_move).is_err() {
            continue;
        }

        let next_ply = ply.saturating_add(1);
        let child_hash = child.zobrist_hash();
        context.push_repetition(child_hash);
        let first_result = if move_index == 0 {
            negamax(&mut child, depth - 1, next_ply, -beta, -alpha, context)
        } else {
            // PVS first tests later moves with a null window.
            negamax(&mut child, depth - 1, next_ply, -alpha - 1, -alpha, context)
        };
        context.pop_repetition();
        let (child_score, _) = first_result?;
        let mut score = -child_score;
        if move_index > 0 && score > alpha && score < beta {
            context.push_repetition(child_hash);
            let research = negamax(&mut child, depth - 1, next_ply, -beta, -alpha, context);
            context.pop_repetition();
            let (child_score, _) = research?;
            score = -child_score;
        }

        if score > best_score {
            best_score = score;
            best_move = Some(chess_move);
        }
        if score > alpha {
            alpha = score;
        }
        if alpha >= beta {
            if is_quiet_move(position, chess_move) {
                record_quiet_cutoff(context, position.side_to_move(), chess_move, depth, ply);
            }
            break;
        }
    }
    let bound = if best_score <= original_alpha {
        Bound::Upper
    } else if best_score >= beta {
        Bound::Lower
    } else {
        Bound::Exact
    };
    if context.transpositions.len() >= MAX_TT_ENTRIES {
        context.transpositions.clear();
    }
    context.transpositions.insert(
        key,
        TranspositionEntry {
            depth,
            score: score_to_table(best_score, ply),
            bound,
            best_move,
        },
    );
    Some((best_score, best_move))
}

fn is_quiet_move(position: &Position, chess_move: Move) -> bool {
    matches!(
        chess_move.kind(),
        MoveKind::Quiet
            | MoveKind::DoublePawnPush
            | MoveKind::KingSideCastle
            | MoveKind::QueenSideCastle
    ) && position.piece_at(chess_move.to()).is_none()
}

fn history_index(chess_move: Move) -> usize {
    usize::from(chess_move.from().index()) * 64 + usize::from(chess_move.to().index())
}

fn record_quiet_cutoff(
    context: &mut SearchContext<'_>,
    color: cwf_core::Color,
    chess_move: Move,
    depth: u8,
    ply: u8,
) {
    let ply_index = usize::from(ply).min(MAX_SEARCH_PLY - 1);
    let previous = context.killers[ply_index][0];
    if previous != Some(chess_move) {
        context.killers[ply_index][1] = previous;
        context.killers[ply_index][0] = Some(chess_move);
    }
    let color_index = if color == cwf_core::Color::White {
        0
    } else {
        1
    };
    let index = history_index(chess_move);
    let bonus = i32::from(depth).pow(2).min(256);
    context.history[color_index][index] = (context.history[color_index][index] + bonus).min(16_384);
}

fn order_moves_with_heuristics(
    position: &Position,
    moves: &mut [Move],
    context: &SearchContext<'_>,
    ply: u8,
) {
    let ply_index = usize::from(ply).min(MAX_SEARCH_PLY - 1);
    let color_index = if position.side_to_move() == cwf_core::Color::White {
        0
    } else {
        1
    };
    let killers = context.killers[ply_index];
    moves.sort_by_key(|chess_move| {
        let mut score = move_order_score(position, *chess_move);
        if is_quiet_move(position, *chess_move) {
            if killers[0] == Some(*chess_move) {
                score += 8_000;
            } else if killers[1] == Some(*chess_move) {
                score += 4_000;
            }
            score += context.history[color_index][history_index(*chess_move)];
        } else {
            // Keep captures and promotions ahead of quiet killer/history moves.
            score += 100_000;
        }
        -score
    });
}

fn score_to_table(score: i32, ply: u8) -> i32 {
    if score >= MATE_SCORE - 100 {
        score + i32::from(ply)
    } else if score <= -MATE_SCORE + 100 {
        score - i32::from(ply)
    } else {
        score
    }
}

fn score_from_table(score: i32, ply: u8) -> i32 {
    if score >= MATE_SCORE - 100 {
        score - i32::from(ply)
    } else if score <= -MATE_SCORE + 100 {
        score + i32::from(ply)
    } else {
        score
    }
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

    if context.repetition_aware
        && ply > 0
        && context
            .repetition_history
            .iter()
            .filter(|hash| **hash == position.zobrist_hash())
            .count()
            >= 3
    {
        return Some(0);
    }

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
        if !in_check {
            return Some(stand_pat);
        }

        // Never stand pat while in check. At the hard quiescence limit, make
        // one final legal-evasion pass and score the resulting positions.
        let mut best = -INFINITY;
        for chess_move in moves {
            let mut child = position.clone();
            if child.make_move(chess_move).is_err() {
                continue;
            }
            let child_hash = child.zobrist_hash();
            context.push_repetition(child_hash);
            let repeated = context.repetition_aware
                && context
                    .repetition_history
                    .iter()
                    .filter(|hash| **hash == child_hash)
                    .count()
                    >= 3;
            let replies = generate_legal_moves(&child).ok()?;
            let score =
                if repeated || child.halfmove_clock() >= 150 || has_insufficient_material(&child) {
                    0
                } else if replies.is_empty() {
                    if child.is_in_check(child.side_to_move()) == Some(true) {
                        MATE_SCORE - i32::from(ply.saturating_add(1))
                    } else {
                        0
                    }
                } else {
                    -evaluate_for_side_to_move(&child)
                };
            context.pop_repetition();
            best = best.max(score);
        }
        return Some(best);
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
        let child_hash = child.zobrist_hash();
        context.push_repetition(child_hash);
        let child_result = quiescence(&mut child, ply.saturating_add(1), -beta, -alpha, context);
        context.pop_repetition();
        let score = -child_result?;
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
    fn repeated_search_node_scores_as_draw_and_skips_transposition_storage() {
        let root = Position::startpos();
        let root_hash = root.zobrist_hash();
        let mut repeated_child = root.clone();
        let knight_move = generate_legal_moves(&root)
            .unwrap()
            .into_iter()
            .find(|chess_move| {
                chess_move.from() == cwf_core::Square::from_algebraic("g1").unwrap()
                    && chess_move.to() == cwf_core::Square::from_algebraic("f3").unwrap()
            })
            .unwrap();
        repeated_child.make_move(knight_move).unwrap();
        let repeated_hash = repeated_child.zobrist_hash();
        let stop = AtomicBool::new(false);
        let mut context = SearchContext {
            stop: &stop,
            started: Instant::now(),
            deadline: None,
            nodes: 0,
            transpositions: HashMap::new(),
            killers: [[None; 2]; MAX_SEARCH_PLY],
            history: [[0; 4096]; 2],
            repetition_history: vec![root_hash, repeated_hash, repeated_hash, repeated_hash],
            repetition_aware: true,
            repetition_context_key: repetition_context_key(&[
                root_hash,
                repeated_hash,
                repeated_hash,
                repeated_hash,
            ]),
        };

        let result = negamax(&mut repeated_child, 2, 1, -INFINITY, INFINITY, &mut context).unwrap();

        assert_eq!(result, (0, None));
        assert!(context.transpositions.is_empty());
    }

    #[test]
    fn repetition_context_key_uses_position_occurrence_multiset() {
        let first = repetition_context_key(&[11, 22, 22]);
        let same_multiset = repetition_context_key(&[22, 11, 22]);
        let different_multiset = repetition_context_key(&[11, 22, 33]);
        assert_eq!(first, same_multiset);
        assert_ne!(first, different_multiset);
    }

    #[test]
    fn detects_threefold_repetition_from_game_history() {
        let position = Position::startpos();
        let hash = position.zobrist_hash();
        assert!(!is_threefold_repetition(&position, &[hash, hash]));
        assert!(is_threefold_repetition(&position, &[hash, hash, hash]));
    }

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
    fn quiescence_at_its_limit_still_escapes_check() {
        let mut position = Position::from_fen("4k3/8/8/8/8/8/4r3/4K3 w - - 0 1").unwrap();
        assert_eq!(position.is_in_check(cwf_core::Color::White), Some(true));
        let stop = AtomicBool::new(false);
        let mut context = SearchContext {
            stop: &stop,
            started: Instant::now(),
            deadline: None,
            nodes: 0,
            transpositions: HashMap::new(),
            killers: [[None; 2]; MAX_SEARCH_PLY],
            history: [[0; 4096]; 2],
            repetition_history: vec![],
            repetition_aware: false,
            repetition_context_key: 0,
        };
        let score = quiescence(
            &mut position,
            MAX_QUIESCENCE_PLY,
            -INFINITY,
            INFINITY,
            &mut context,
        )
        .expect("checked position should have a legal evasion");
        assert!(score > -INFINITY);
    }

    #[test]
    fn killer_move_is_prioritised_among_quiet_moves() {
        let position = Position::startpos();
        let stop = AtomicBool::new(false);
        let mut context = SearchContext {
            stop: &stop,
            started: Instant::now(),
            deadline: None,
            nodes: 0,
            transpositions: HashMap::new(),
            killers: [[None; 2]; MAX_SEARCH_PLY],
            history: [[0; 4096]; 2],
            repetition_history: vec![],
            repetition_aware: false,
            repetition_context_key: 0,
        };
        let killer = Move::new(
            cwf_core::Square::from_algebraic("e2").unwrap(),
            cwf_core::Square::from_algebraic("e4").unwrap(),
            MoveKind::DoublePawnPush,
        );
        context.killers[0][0] = Some(killer);
        let mut moves = generate_legal_moves(&position).unwrap();
        order_moves_with_heuristics(&position, &mut moves, &context, 0);
        assert_eq!(moves.first(), Some(&killer));
    }

    #[test]
    fn quiet_cutoff_updates_killer_and_history_tables() {
        let stop = AtomicBool::new(false);
        let mut context = SearchContext {
            stop: &stop,
            started: Instant::now(),
            deadline: None,
            nodes: 0,
            transpositions: HashMap::new(),
            killers: [[None; 2]; MAX_SEARCH_PLY],
            history: [[0; 4096]; 2],
            repetition_history: vec![],
            repetition_aware: false,
            repetition_context_key: 0,
        };
        let quiet = Move::new(
            cwf_core::Square::from_algebraic("g1").unwrap(),
            cwf_core::Square::from_algebraic("f3").unwrap(),
            MoveKind::Quiet,
        );
        record_quiet_cutoff(&mut context, cwf_core::Color::White, quiet, 4, 2);
        assert_eq!(context.killers[2][0], Some(quiet));
        assert_eq!(context.history[0][history_index(quiet)], 16);
        assert_eq!(context.history[1][history_index(quiet)], 0);
    }

    #[test]
    fn transposition_key_distinguishes_the_automatic_draw_clock() {
        let early = Position::startpos();
        let mut near_draw = early.clone();
        near_draw.set_halfmove_clock(149);
        assert_eq!(early.zobrist_hash(), near_draw.zobrist_hash());
        assert_ne!(transposition_key(&early), transposition_key(&near_draw));
    }

    #[test]
    fn transposition_table_reuses_a_previously_searched_position() {
        let position = Position::startpos();
        let stop = AtomicBool::new(false);
        let mut context = SearchContext {
            stop: &stop,
            started: Instant::now(),
            deadline: None,
            nodes: 0,
            transpositions: HashMap::new(),
            killers: [[None; 2]; MAX_SEARCH_PLY],
            history: [[0; 4096]; 2],
            repetition_history: vec![],
            repetition_aware: false,
            repetition_context_key: 0,
        };
        let mut first_position = position.clone();
        let first = negamax(&mut first_position, 3, 0, -INFINITY, INFINITY, &mut context)
            .expect("first search should complete");
        let first_nodes = context.nodes;
        assert!(first_nodes > 1);

        let mut second_position = position;
        let second = negamax(
            &mut second_position,
            3,
            0,
            -INFINITY,
            INFINITY,
            &mut context,
        )
        .expect("cached search should complete");
        assert_eq!(second, first);
        assert_eq!(context.nodes, first_nodes + 1);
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
