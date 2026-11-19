use std::process::ExitCode;
use std::sync::atomic::AtomicBool;

use cwf_core::Position;
use cwf_engine::{play_self_game, run_baseline_match};
use cwf_search::{SearchLimits, search_with_history};
use cwf_uci::run_uci;

fn run_bench(depth: u8) -> ExitCode {
    const POSITIONS: [(&str, &str); 4] = [
        (
            "startpos",
            "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1",
        ),
        (
            "opening",
            "r1bqk2r/pppp1ppp/2n2n2/2b1p3/2B1P3/2N2N2/PPPP1PPP/R1BQK2R w KQkq - 4 5",
        ),
        ("endgame", "8/5pk1/6p1/8/8/5P2/5KPP/8 w - - 0 40"),
        ("mate-in-one", "7k/8/5KQ1/8/8/8/8/8 w - - 0 1"),
    ];

    println!("case,depth,score_cp,nodes,elapsed_ms,nps,bestmove");
    for (name, fen) in POSITIONS {
        let position = match Position::from_fen(fen) {
            Ok(position) => position,
            Err(error) => {
                eprintln!("Invalid benchmark position {name}: {error}");
                return ExitCode::FAILURE;
            }
        };
        let result = match search_with_history(
            &position,
            SearchLimits {
                max_depth: depth,
                move_time: None,
            },
            &AtomicBool::new(false),
            &[],
        ) {
            Ok(result) => result,
            Err(error) => {
                eprintln!("Benchmark search failed for {name}: {error:?}");
                return ExitCode::FAILURE;
            }
        };
        let elapsed_ms = result.elapsed.as_millis();
        let elapsed_nanos = result.elapsed.as_nanos();
        let nps = (u128::from(result.nodes) * 1_000_000_000)
            .checked_div(elapsed_nanos)
            .unwrap_or(0)
            .min(u128::from(u64::MAX)) as u64;
        let best_move = result
            .best_move
            .map(cwf_engine::format_coordinate_move)
            .unwrap_or_else(|| "0000".to_owned());
        println!(
            "{name},{},{},{},{},{nps},{best_move}",
            result.completed_depth, result.score_cp, result.nodes, elapsed_ms
        );
    }
    ExitCode::SUCCESS
}

fn main() -> ExitCode {
    let mut args = std::env::args().skip(1);
    let command = args.next().unwrap_or_else(|| "--uci".to_owned());

    match command.as_str() {
        "--uci" => {
            run_uci();
            ExitCode::SUCCESS
        }
        "--bench" => {
            let depth = match args.next() {
                Some(value) => match value.parse::<u8>() {
                    Ok(value) if (1..=12).contains(&value) => value,
                    _ => {
                        eprintln!("Expected a benchmark depth from 1 to 12.");
                        return ExitCode::from(2);
                    }
                },
                None => 5,
            };
            run_bench(depth)
        }
        "--match" => {
            let Some(baseline_path) = args.next() else {
                eprintln!("Usage: cwf-engine --match BASELINE_ENGINE [GAMES] [DEPTH] [MAX_PLIES]");
                return ExitCode::from(2);
            };
            let parse =
                |value: Option<String>, default: usize, name: &str| -> Result<usize, ExitCode> {
                    match value {
                        Some(value) => value.parse::<usize>().map_err(|_| {
                            eprintln!("Invalid {name}: {value}");
                            ExitCode::from(2)
                        }),
                        None => Ok(default),
                    }
                };
            let games = match parse(args.next(), 4, "game count") {
                Ok(value) if value <= u8::MAX as usize => value as u8,
                Ok(_) => {
                    eprintln!("Game count is too large.");
                    return ExitCode::from(2);
                }
                Err(code) => return code,
            };
            let depth = match parse(args.next(), 3, "depth") {
                Ok(value) if value <= u8::MAX as usize => value as u8,
                Ok(_) => {
                    eprintln!("Depth is too large.");
                    return ExitCode::from(2);
                }
                Err(code) => return code,
            };
            let max_plies = match parse(args.next(), 80, "ply cap") {
                Ok(value) => value,
                Err(code) => return code,
            };
            match run_baseline_match(&baseline_path, games, depth, max_plies) {
                Ok(()) => ExitCode::SUCCESS,
                Err(error) => {
                    eprintln!("Match failed: {error}");
                    ExitCode::FAILURE
                }
            }
        }
        "--self-play" => {
            let max_plies = match args.next() {
                Some(value) => match value.parse::<usize>() {
                    Ok(value) if value <= 10_000 => value,
                    _ => {
                        eprintln!("Expected a ply limit from 0 to 10000.");
                        return ExitCode::from(2);
                    }
                },
                None => 120,
            };

            match play_self_game(Position::startpos(), max_plies) {
                Ok(record) => {
                    println!("CodeWithFaith Chess Engine — deterministic self-play");
                    for (index, chess_move) in record.moves.iter().enumerate() {
                        if index % 2 == 0 {
                            print!("{}. ", index / 2 + 1);
                        }
                        print!("{chess_move} ");
                        if index % 2 == 1 {
                            println!();
                        }
                    }
                    if record.moves.len() % 2 == 1 {
                        println!();
                    }
                    println!("Plies played: {}", record.moves.len());
                    println!(
                        "Result: {}",
                        record.status.map_or_else(
                            || format!("ply limit reached ({max_plies})"),
                            |status| format!("{status:?}")
                        )
                    );
                    println!("Final FEN: {}", record.final_fen);
                    ExitCode::SUCCESS
                }
                Err(error) => {
                    eprintln!("Game failed: {error:?}");
                    ExitCode::FAILURE
                }
            }
        }
        "--help" | "-h" | "help" => {
            println!("CodeWithFaith Chess Engine");
            println!();
            println!("Usage:");
            println!("  cwf-engine [--uci]");
            println!("  cwf-engine --self-play [MAX_PLIES]");
            println!("  cwf-engine --match BASELINE_ENGINE [GAMES] [DEPTH] [MAX_PLIES]");
            println!("  cwf-engine --bench [DEPTH]");
            println!();
            println!("With no arguments, the engine starts in UCI mode.");
            ExitCode::SUCCESS
        }
        _ => {
            eprintln!("Unknown command: {command}");
            eprintln!("Run cwf-engine --help for usage.");
            ExitCode::from(2)
        }
    }
}
