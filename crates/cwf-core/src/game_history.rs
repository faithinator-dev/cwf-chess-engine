//! Position-hash history for repetition rules.
use crate::Position;

/// Repetition history for one game. The initial position is recorded on creation.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GameHistory {
    hashes: Vec<u64>,
}

impl GameHistory {
    pub fn new(initial_position: &Position) -> Self {
        Self {
            hashes: vec![initial_position.zobrist_hash()],
        }
    }

    /// Records the position after a successfully applied move.
    pub fn record(&mut self, position: &Position) {
        self.hashes.push(position.zobrist_hash());
    }

    /// Returns the chronological hashes, including the current position.
    pub fn position_hashes(&self) -> &[u64] {
        &self.hashes
    }

    /// Counts occurrences of the supplied position in this game's history.
    pub fn occurrences(&self, position: &Position) -> usize {
        let hash = position.zobrist_hash();
        self.hashes
            .iter()
            .filter(|candidate| **candidate == hash)
            .count()
    }

    /// Three occurrences make a threefold-repetition draw claim available.
    pub fn can_claim_threefold_repetition(&self, position: &Position) -> bool {
        self.occurrences(position) >= 3
    }

    /// Five occurrences make the draw automatic under the FIDE rules.
    pub fn is_fivefold_repetition(&self, position: &Position) -> bool {
        self.occurrences(position) >= 5
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn records_threefold_and_fivefold_occurrences() {
        let position = Position::startpos();
        let mut history = GameHistory::new(&position);
        assert_eq!(history.occurrences(&position), 1);
        history.record(&position);
        assert!(!history.can_claim_threefold_repetition(&position));
        history.record(&position);
        assert!(history.can_claim_threefold_repetition(&position));
        assert!(!history.is_fivefold_repetition(&position));
        history.record(&position);
        history.record(&position);
        assert!(history.is_fivefold_repetition(&position));
    }

    #[test]
    fn distinct_position_state_does_not_count_as_the_same_occurrence() {
        let position = Position::startpos();
        let mut changed = position.clone();
        changed.set_side_to_move(crate::Color::Black);
        let history = GameHistory::new(&position);
        assert_eq!(history.occurrences(&changed), 0);
    }
}
