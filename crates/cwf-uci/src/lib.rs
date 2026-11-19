//! UCI text protocol adapter.
//!
//! The protocol runs over stdin/stdout. Search executes on a worker thread so
//! the command loop can receive stop, position, and readiness messages.

use std::collections::VecDeque;
use std::io::{self, BufRead};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, mpsc};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use cwf_core::{Position, generate_legal_moves};
use cwf_search::{SearchLimits, SearchResult, search_with_history};

enum Event {
    Command(String),
    SearchFinished {
        id: u64,
        result: Result<SearchResult, String>,
    },
    InputClosed,
}

struct ActiveSearch {
    id: u64,
    stop: Arc<AtomicBool>,
    handle: JoinHandle<()>,
}

/// Starts the UCI command loop. This function owns stdin/stdout until quit or EOF.
pub fn run_uci() {
    let (sender, receiver) = mpsc::channel::<Event>();
    let input_sender = sender.clone();
    thread::spawn(move || {
        for line in io::stdin().lock().lines() {
            match line {
                Ok(line) => {
                    if input_sender.send(Event::Command(line)).is_err() {
                        break;
                    }
                }
                Err(_) => break,
            }
        }
        let _ = input_sender.send(Event::InputClosed);
    });

    let mut position = Position::startpos();
    let mut position_history = vec![position.zobrist_hash()];
    let mut active: Option<ActiveSearch> = None;
    let mut pending = VecDeque::new();
    let mut next_search_id = 1_u64;

    loop {
        let command = match pending.pop_front() {
            Some(command) => command,
            None => match receiver.recv() {
                Ok(Event::Command(command)) => command,
                Ok(Event::SearchFinished { id, result }) => {
                    emit_search_result(result);
                    clear_finished_search(id, &mut active);
                    continue;
                }
                Ok(Event::InputClosed) => {
                    stop_and_wait(&receiver, &mut pending, &mut active);
                    break;
                }
                Err(_) => break,
            },
        };

        let mut parts = command.split_whitespace();
        let Some(verb) = parts.next() else {
            continue;
        };

        match verb {
            "uci" => {
                println!("id name CodeWithFaith Chess Engine");
                println!("id author CodeWithFaith");
                println!("uciok");
            }
            "isready" => println!("readyok"),
            "ucinewgame" => {
                stop_and_wait(&receiver, &mut pending, &mut active);
                position_history.clear();
                position_history.push(position.zobrist_hash());
            }
            "position" => {
                stop_and_wait(&receiver, &mut pending, &mut active);
                match parse_position(&command) {
                    Ok((next_position, next_history)) => {
                        position = next_position;
                        position_history = next_history;
                    }
                    Err(error) => println!("info string position error: {error}"),
                }
            }
            "go" => {
                stop_and_wait(&receiver, &mut pending, &mut active);
                let limits = parse_go_limits(&command, position.side_to_move());
                let search_position = position.clone();
                let previous_positions =
                    position_history[..position_history.len().saturating_sub(1)].to_vec();
                let stop = Arc::new(AtomicBool::new(false));
                let worker_stop = Arc::clone(&stop);
                let worker_sender = sender.clone();
                let id = next_search_id;
                next_search_id = next_search_id.saturating_add(1);
                let handle = thread::spawn(move || {
                    let result = search_with_history(
                        &search_position,
                        limits,
                        &worker_stop,
                        &previous_positions,
                    )
                    .map_err(|error| format!("{error:?}"));
                    let _ = worker_sender.send(Event::SearchFinished { id, result });
                });
                active = Some(ActiveSearch { id, stop, handle });
            }
            "stop" => stop_and_wait(&receiver, &mut pending, &mut active),
            "debug" | "ponderhit" | "register" => {}
            "setoption" => println!("info string no configurable options are available yet"),
            "quit" => {
                stop_and_wait(&receiver, &mut pending, &mut active);
                break;
            }
            _ => println!("info string unknown command: {verb}"),
        }
    }
}

fn clear_finished_search(id: u64, active: &mut Option<ActiveSearch>) {
    if active.as_ref().is_some_and(|search| search.id == id) {
        if let Some(search) = active.take() {
            let _ = search.handle.join();
        }
    }
}

fn stop_and_wait(
    receiver: &mpsc::Receiver<Event>,
    pending: &mut VecDeque<String>,
    active: &mut Option<ActiveSearch>,
) {
    let Some(search) = active.as_ref() else {
        return;
    };
    search.stop.store(true, Ordering::Relaxed);

    while let Some(id) = active.as_ref().map(|search| search.id) {
        match receiver.recv() {
            Ok(Event::Command(command)) => pending.push_back(command),
            Ok(Event::InputClosed) => {
                if let Some(search) = active.as_ref() {
                    search.stop.store(true, Ordering::Relaxed);
                }
            }
            Ok(Event::SearchFinished {
                id: finished_id,
                result,
            }) => {
                emit_search_result(result);
                clear_finished_search(finished_id, active);
                if finished_id == id {
                    break;
                }
            }
            Err(_) => {
                if let Some(search) = active.take() {
                    let _ = search.handle.join();
                }
                break;
            }
        }
    }
}

fn emit_search_result(result: Result<SearchResult, String>) {
    match result {
        Ok(result) => {
            let elapsed_ms = result.elapsed.as_millis();
            let nps = if elapsed_ms == 0 {
                result.nodes
            } else {
                result.nodes.saturating_mul(1000) / elapsed_ms as u64
            };
            let pv = result
                .best_move
                .map(format_uci_move)
                .unwrap_or_else(|| "0000".to_owned());
            println!(
                "info depth {} score cp {} nodes {} nps {} time {} pv {}",
                result.completed_depth, result.score_cp, result.nodes, nps, elapsed_ms, pv
            );
            println!("bestmove {pv}");
        }
        Err(error) => {
            println!("info string search error: {error}");
            println!("bestmove 0000");
        }
    }
}

fn parse_position(command: &str) -> Result<(Position, Vec<u64>), String> {
    let tokens: Vec<&str> = command.split_whitespace().collect();
    if tokens.len() < 2 {
        return Err("expected startpos or fen".to_owned());
    }
    let moves_index = tokens.iter().position(|token| *token == "moves");
    let base_end = moves_index.unwrap_or(tokens.len());
    let mut position = match tokens[1] {
        "startpos" => Position::startpos(),
        "fen" => {
            if base_end < 8 {
                return Err("FEN requires six fields".to_owned());
            }
            Position::from_fen(&tokens[2..base_end].join(" "))
                .map_err(|error| format!("invalid FEN: {error}"))?
        }
        other => return Err(format!("unsupported position form: {other}")),
    };

    let mut position_history = vec![position.zobrist_hash()];
    if let Some(index) = moves_index {
        for notation in &tokens[index + 1..] {
            let legal = generate_legal_moves(&position)
                .map_err(|error| format!("cannot generate legal moves: {error:?}"))?;
            let chess_move = legal
                .into_iter()
                .find(|candidate| format_uci_move(*candidate) == *notation)
                .ok_or_else(|| format!("illegal or unrecognized move: {notation}"))?;
            position
                .make_move(chess_move)
                .map_err(|error| format!("could not apply move {notation}: {error:?}"))?;
            position_history.push(position.zobrist_hash());
        }
    }
    Ok((position, position_history))
}

fn parse_go_limits(command: &str, side_to_move: cwf_core::Color) -> SearchLimits {
    let tokens: Vec<&str> = command.split_whitespace().collect();
    let mut depth = None;
    let mut move_time = None;
    let mut white_time = None;
    let mut black_time = None;
    let mut white_increment = 0_u64;
    let mut black_increment = 0_u64;
    let mut infinite = false;

    let mut index = 1;
    while index < tokens.len() {
        let value = tokens
            .get(index + 1)
            .and_then(|value| value.parse::<u64>().ok());
        match tokens[index] {
            "depth" => depth = value.map(|value| value.clamp(1, 64) as u8),
            "movetime" => move_time = value.map(Duration::from_millis),
            "wtime" => white_time = value,
            "btime" => black_time = value,
            "winc" => white_increment = value.unwrap_or(0),
            "binc" => black_increment = value.unwrap_or(0),
            "infinite" => infinite = true,
            _ => {}
        }
        if value.is_some()
            && matches!(
                tokens[index],
                "depth" | "movetime" | "wtime" | "btime" | "winc" | "binc"
            )
        {
            index += 1;
        }
        index += 1;
    }

    if move_time.is_none() && !infinite {
        let (remaining, increment) = match side_to_move {
            cwf_core::Color::White => (white_time, white_increment),
            cwf_core::Color::Black => (black_time, black_increment),
        };
        if let Some(remaining) = remaining {
            let allocation = (remaining / 30).saturating_add(increment.saturating_mul(3) / 4);
            move_time = Some(Duration::from_millis(allocation.min(remaining)));
        }
    }

    let fallback_depth = if infinite || move_time.is_some() {
        64
    } else {
        4
    };
    SearchLimits {
        max_depth: depth.unwrap_or(fallback_depth),
        move_time,
    }
}

fn format_uci_move(chess_move: cwf_core::Move) -> String {
    let mut output = format!("{}{}", chess_move.from(), chess_move.to());
    let promotion = match chess_move.kind() {
        cwf_core::MoveKind::Promotion(kind) | cwf_core::MoveKind::PromotionCapture(kind) => {
            Some(kind)
        }
        _ => None,
    };
    if let Some(kind) = promotion {
        output.push(match kind {
            cwf_core::PieceKind::Queen => 'q',
            cwf_core::PieceKind::Rook => 'r',
            cwf_core::PieceKind::Bishop => 'b',
            cwf_core::PieceKind::Knight => 'n',
            _ => unreachable!("only promotion piece kinds are generated"),
        });
    }
    output
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn promotion_moves_use_the_required_uci_suffix() {
        let position = Position::from_fen("4k3/P7/8/8/8/8/8/4K3 w - - 0 1").unwrap();
        let promotion = generate_legal_moves(&position)
            .unwrap()
            .into_iter()
            .find(|chess_move| {
                matches!(
                    chess_move.kind(),
                    cwf_core::MoveKind::Promotion(cwf_core::PieceKind::Queen)
                )
            })
            .unwrap();
        assert_eq!(format_uci_move(promotion), "a7a8q");
    }

    #[test]
    fn zero_movetime_is_preserved_as_an_immediate_deadline() {
        let limits = parse_go_limits("go movetime 0", cwf_core::Color::White);
        assert_eq!(limits.move_time, Some(Duration::ZERO));
    }

    #[test]
    fn parses_start_position_and_uci_move_sequence() {
        let (position, history) = parse_position("position startpos moves e2e4 e7e5 g1f3").unwrap();
        assert_eq!(history.len(), 4);
        assert_eq!(position.side_to_move(), cwf_core::Color::Black);
        assert_eq!(
            position
                .piece_at(cwf_core::Square::from_algebraic("f3").unwrap())
                .unwrap()
                .kind(),
            cwf_core::PieceKind::Knight
        );
    }

    #[test]
    fn parses_fen_position() {
        let fen = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1";
        let (position, history) = parse_position(&format!("position fen {fen}")).unwrap();
        assert_eq!(history.len(), 1);
        assert_eq!(position, Position::startpos());
    }

    #[test]
    fn tracks_repeated_positions_in_uci_move_history() {
        let command = "position startpos moves g1f3 g8f6 f3g1 f6g8 g1f3 g8f6 f3g1 f6g8";
        let (position, history) = parse_position(command).unwrap();
        let root_hash = position.zobrist_hash();
        assert_eq!(history.len(), 9);
        assert_eq!(history.iter().filter(|hash| **hash == root_hash).count(), 3);
    }

    #[test]
    fn rejects_illegal_position_moves() {
        assert!(parse_position("position startpos moves e2e5").is_err());
    }

    #[test]
    fn allocates_a_bounded_slice_from_clock_and_increment() {
        let limits = parse_go_limits(
            "go wtime 30000 btime 40000 winc 1000 binc 500",
            cwf_core::Color::White,
        );
        assert_eq!(limits.move_time, Some(Duration::from_millis(1750)));
    }

    #[test]
    fn parses_depth_and_movetime_limits() {
        let depth = parse_go_limits("go depth 7", cwf_core::Color::White);
        assert_eq!(depth.max_depth, 7);
        let timed = parse_go_limits("go movetime 250", cwf_core::Color::White);
        assert_eq!(timed.move_time, Some(Duration::from_millis(250)));
    }
}
