//! Game orchestration for the first playable CWF Engine milestone.

use cwf_core::{
    GameHistory, GameStatus, Move, MoveError, MoveGenerationError, MoveKind, Position,
    game_status_with_history,
};
use std::sync::atomic::AtomicBool;

mod match_runner;
pub use match_runner::run_baseline_match;

use cwf_search::{SearchLimits, search_with_history};

/// A reproducible coordinate-notation game transcript.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GameRecord {
    pub moves: Vec<String>,
    /// None means the configured ply limit was reached before a rules outcome.
    pub status: Option<GameStatus>,
    pub final_fen: String,
}

/// Errors surfaced by the game runner.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum GameError {
    MoveGeneration(MoveGenerationError),
    MoveApplication(MoveError),
}

impl From<MoveGenerationError> for GameError {
    fn from(error: MoveGenerationError) -> Self {
        Self::MoveGeneration(error)
    }
}

impl From<MoveError> for GameError {
    fn from(error: MoveError) -> Self {
        Self::MoveApplication(error)
    }
}

/// Plays both sides using the baseline selector, stopping at a terminal
/// position or at max_plies. A zero limit returns the unchanged position.
pub fn play_self_game(mut position: Position, max_plies: usize) -> Result<GameRecord, GameError> {
    let mut transcript = Vec::with_capacity(max_plies.min(256));
    let mut history = GameHistory::new(&position);

    for _ in 0..max_plies {
        match game_status_with_history(&position, &history)? {
            GameStatus::Ongoing => {}
            terminal => {
                return Ok(GameRecord {
                    moves: transcript,
                    status: Some(terminal),
                    final_fen: position.to_fen(),
                });
            }
        }

        let previous_positions = &history.position_hashes()[..history.position_hashes().len() - 1];
        let search_result = search_with_history(
            &position,
            SearchLimits {
                max_depth: 2,
                move_time: None,
            },
            &AtomicBool::new(false),
            previous_positions,
        )?;
        let chess_move = search_result.best_move.ok_or(GameError::MoveGeneration(
            MoveGenerationError::MissingKing(position.side_to_move()),
        ))?;
        transcript.push(format_coordinate_move(chess_move));
        position.make_move(chess_move)?;
        history.record(&position);
    }

    let status = match game_status_with_history(&position, &history)? {
        GameStatus::Ongoing => None,
        terminal => Some(terminal),
    };

    Ok(GameRecord {
        moves: transcript,
        status,
        final_fen: position.to_fen(),
    })
}

/// Formats a move in UCI coordinate notation, including promotion suffixes.
pub fn format_coordinate_move(chess_move: Move) -> String {
    let mut output = format!("{}{}", chess_move.from(), chess_move.to());
    let promotion = match chess_move.kind() {
        MoveKind::Promotion(kind) | MoveKind::PromotionCapture(kind) => Some(kind),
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
    use cwf_core::{Color, generate_legal_moves};

    #[test]
    fn complete_game_finishes_with_a_mate_in_one() {
        let start = Position::from_fen("7k/8/5KQ1/8/8/8/8/8 w - - 0 1").unwrap();
        let record = play_self_game(start, 4).unwrap();
        assert_eq!(
            record.status,
            Some(GameStatus::Checkmate {
                winner: Color::White
            })
        );
        assert_eq!(record.moves.len(), 1);
        assert_eq!(record.moves[0], "g6g7");
    }

    #[test]
    fn self_play_transcript_contains_only_legal_moves() {
        let mut position = Position::startpos();
        let record = play_self_game(position.clone(), 32).unwrap();
        assert_eq!(record.moves.len(), 32);

        for notation in &record.moves {
            let legal = generate_legal_moves(&position).unwrap();
            let selected = legal
                .into_iter()
                .find(|chess_move| format_coordinate_move(*chess_move) == *notation)
                .expect("every transcript move must be legal");
            position.make_move(selected).unwrap();
        }
        assert_eq!(position.to_fen(), record.final_fen);
    }
}
