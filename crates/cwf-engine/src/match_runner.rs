//! Diagnostic color-balanced matches against a prior UCI engine binary.
use crate::format_coordinate_move;
use cwf_core::{
    Color, GameHistory, GameStatus, Position, can_claim_fifty_move_draw,
    can_claim_threefold_repetition, game_status_with_history, generate_legal_moves,
};
use cwf_search::{SearchLimits, search_with_history};
use std::io::{BufRead, BufReader, Write};
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};
use std::sync::atomic::AtomicBool;

struct UciOpponent {
    child: Child,
    input: ChildStdin,
    output: BufReader<ChildStdout>,
}

impl Drop for UciOpponent {
    fn drop(&mut self) {
        let _ = writeln!(self.input, "quit");
        let _ = self.input.flush();
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

impl UciOpponent {
    fn start(path: &str) -> Result<Self, String> {
        let mut child = Command::new(path)
            .arg("--uci")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|error| format!("could not start baseline engine: {error}"))?;
        let input = child.stdin.take().ok_or("baseline stdin unavailable")?;
        let output = BufReader::new(child.stdout.take().ok_or("baseline stdout unavailable")?);
        let mut engine = Self {
            child,
            input,
            output,
        };
        engine.send("uci")?;
        engine.wait_for("uciok")?;
        engine.send("isready")?;
        engine.wait_for("readyok")?;
        Ok(engine)
    }

    fn send(&mut self, command: &str) -> Result<(), String> {
        writeln!(self.input, "{command}").map_err(|error| format!("UCI write failed: {error}"))?;
        self.input
            .flush()
            .map_err(|error| format!("UCI flush failed: {error}"))
    }

    fn wait_for(&mut self, expected: &str) -> Result<(), String> {
        let mut line = String::new();
        loop {
            line.clear();
            let bytes = self
                .output
                .read_line(&mut line)
                .map_err(|error| format!("UCI read failed: {error}"))?;
            if bytes == 0 {
                return Err(format!("baseline engine exited before {expected}"));
            }
            if line.trim() == expected {
                return Ok(());
            }
        }
    }

    fn new_game(&mut self) -> Result<(), String> {
        self.send("ucinewgame")
    }

    fn best_move(&mut self, moves: &[String], depth: u8) -> Result<String, String> {
        let mut position = String::from("position startpos");
        if !moves.is_empty() {
            position.push_str(" moves ");
            position.push_str(&moves.join(" "));
        }
        self.send(&position)?;
        self.send(&format!("go depth {depth}"))?;
        let mut line = String::new();
        loop {
            line.clear();
            let bytes = self
                .output
                .read_line(&mut line)
                .map_err(|error| format!("UCI read failed: {error}"))?;
            if bytes == 0 {
                return Err("baseline engine exited during search".to_owned());
            }
            if let Some(notation) = line.trim().strip_prefix("bestmove ") {
                return notation
                    .split_whitespace()
                    .next()
                    .map(str::to_owned)
                    .ok_or_else(|| "baseline returned an empty bestmove".to_owned());
            }
        }
    }

    fn shutdown(mut self) {
        let _ = self.send("quit");
        let _ = self.child.wait();
    }
}

#[derive(Clone, Copy)]
enum MatchResult {
    CurrentWin,
    BaselineWin,
    Draw,
}

fn play_one_game(
    opponent: &mut UciOpponent,
    opening: &[&str],
    current_is_white: bool,
    depth: u8,
    max_plies: usize,
) -> Result<(MatchResult, usize, String, Vec<String>), String> {
    opponent.new_game()?;
    let mut position = Position::startpos();
    let mut history = GameHistory::new(&position);
    let mut moves = Vec::with_capacity(max_plies.min(160));
    for notation in opening {
        let chess_move = generate_legal_moves(&position)
            .map_err(|error| format!("opening move generation failed: {error:?}"))?
            .into_iter()
            .find(|candidate| format_coordinate_move(*candidate) == *notation)
            .ok_or_else(|| format!("invalid match opening move {notation}"))?;
        position
            .make_move(chess_move)
            .map_err(|error| format!("opening move application failed: {error:?}"))?;
        history.record(&position);
        moves.push((*notation).to_owned());
    }

    for _ in moves.len()..max_plies {
        match game_status_with_history(&position, &history)
            .map_err(|error| format!("rules status failed: {error:?}"))?
        {
            GameStatus::Checkmate { winner } => {
                let current_won = (winner == Color::White) == current_is_white;
                return Ok((
                    if current_won {
                        MatchResult::CurrentWin
                    } else {
                        MatchResult::BaselineWin
                    },
                    moves.len(),
                    "checkmate".to_owned(),
                    moves,
                ));
            }
            GameStatus::Ongoing => {}
            _ => {
                return Ok((
                    MatchResult::Draw,
                    moves.len(),
                    "automatic-draw".to_owned(),
                    moves,
                ));
            }
        }

        if can_claim_threefold_repetition(&position, &history)
            || can_claim_fifty_move_draw(&position)
        {
            return Ok((
                MatchResult::Draw,
                moves.len(),
                "claimable-draw".to_owned(),
                moves,
            ));
        }

        let current_to_move = (position.side_to_move() == Color::White) == current_is_white;
        let chess_move = if current_to_move {
            let previous = &history.position_hashes()[..history.position_hashes().len() - 1];
            search_with_history(
                &position,
                SearchLimits {
                    max_depth: depth,
                    move_time: None,
                },
                &AtomicBool::new(false),
                previous,
            )
            .map_err(|error| format!("current engine search failed: {error:?}"))?
            .best_move
            .ok_or_else(|| {
                "current engine returned no move in a non-terminal position".to_owned()
            })?
        } else {
            let notation = opponent.best_move(&moves, depth)?;
            generate_legal_moves(&position)
                .map_err(|error| format!("legal move generation failed: {error:?}"))?
                .into_iter()
                .find(|candidate| format_coordinate_move(*candidate) == notation)
                .ok_or_else(|| format!("baseline returned illegal move {notation}"))?
        };

        let notation = format_coordinate_move(chess_move);
        position
            .make_move(chess_move)
            .map_err(|error| format!("move application failed: {error:?}"))?;
        history.record(&position);
        moves.push(notation);
    }

    match game_status_with_history(&position, &history)
        .map_err(|error| format!("final rules status failed: {error:?}"))?
    {
        GameStatus::Checkmate { winner } => {
            let current_won = (winner == Color::White) == current_is_white;
            Ok((
                if current_won {
                    MatchResult::CurrentWin
                } else {
                    MatchResult::BaselineWin
                },
                moves.len(),
                "checkmate".to_owned(),
                moves,
            ))
        }
        _ => Ok((MatchResult::Draw, moves.len(), "ply-cap".to_owned(), moves)),
    }
}

/// Runs an even number of games, alternating the current engine's colour.
pub fn run_baseline_match(
    baseline_path: &str,
    games: u8,
    depth: u8,
    max_plies: usize,
) -> Result<(), String> {
    if games < 2 || games % 2 != 0 || !(1..=8).contains(&depth) || max_plies == 0 {
        return Err(
            "match requires an even game count >= 2, depth 1..=8, and positive ply cap".to_owned(),
        );
    }
    let mut opponent = UciOpponent::start(baseline_path)?;
    let mut current_wins = 0_u8;
    let mut baseline_wins = 0_u8;
    let mut draws = 0_u8;
    const OPENINGS: [(&str, &[&str]); 12] = [
        (
            "ruy-lopez",
            &["e2e4", "e7e5", "g1f3", "b8c6", "f1b5", "a7a6"],
        ),
        (
            "queens-gambit",
            &["d2d4", "d7d5", "c2c4", "e7e6", "b1c3", "g8f6"],
        ),
        ("english", &["c2c4", "e7e5", "b1c3", "g8f6", "g2g3", "d7d5"]),
        ("reti", &["g1f3", "d7d5", "g2g3", "c7c5", "f1g2", "b8c6"]),
        ("italian", &["e2e4", "e7e5", "g1f3", "b8c6", "f1c4", "f8c5"]),
        (
            "sicilian",
            &["e2e4", "c7c5", "g1f3", "d7d6", "d2d4", "c5d4"],
        ),
        ("french", &["e2e4", "e7e6", "d2d4", "d7d5", "b1c3", "g8f6"]),
        (
            "caro-kann",
            &["e2e4", "c7c6", "d2d4", "d7d5", "b1c3", "d5e4"],
        ),
        ("slav", &["d2d4", "d7d5", "c2c4", "c7c6", "b1c3", "g8f6"]),
        (
            "kings-indian",
            &["d2d4", "g8f6", "c2c4", "g7g6", "b1c3", "f8g7"],
        ),
        (
            "nimzo-indian",
            &["d2d4", "g8f6", "c2c4", "e7e6", "b1c3", "f8b4"],
        ),
        (
            "scandinavian",
            &["e2e4", "d7d5", "e4d5", "d8d5", "b1c3", "d5a5"],
        ),
    ];
    if usize::from(games) > OPENINGS.len() * 2 {
        return Err("diagnostic match supports at most 24 games".to_owned());
    }
    println!("game,opening,current_colour,result,plies,termination,moves");
    for game in 0..games {
        let opening = OPENINGS[usize::from(game / 2)];
        let current_is_white = game % 2 == 0;
        let (result, plies, termination, moves) =
            play_one_game(&mut opponent, opening.1, current_is_white, depth, max_plies)?;
        let result_text = match result {
            MatchResult::CurrentWin => {
                current_wins += 1;
                "current-win"
            }
            MatchResult::BaselineWin => {
                baseline_wins += 1;
                "baseline-win"
            }
            MatchResult::Draw => {
                draws += 1;
                "draw"
            }
        };
        println!(
            "{},{},{},{},{},{},{}",
            game + 1,
            opening.0,
            if current_is_white { "white" } else { "black" },
            result_text,
            plies,
            termination,
            moves.join(" ")
        );
    }
    opponent.shutdown();
    println!(
        "summary,current-engine,{} wins; baseline,{} wins; draws,{}",
        current_wins, baseline_wins, draws
    );
    println!("note,diagnostic sample only; not an Elo estimate");
    Ok(())
}
