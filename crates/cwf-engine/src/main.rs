use std::process::ExitCode;

use cwf_core::Position;
use cwf_engine::play_self_game;
use cwf_uci::run_uci;

fn main() -> ExitCode {
    let mut args = std::env::args().skip(1);
    let command = args.next().unwrap_or_else(|| "--uci".to_owned());

    match command.as_str() {
        "--uci" => {
            run_uci();
            ExitCode::SUCCESS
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
