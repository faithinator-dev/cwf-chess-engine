/// A 64-bit set of chessboard squares.
///
/// Bit zero represents a1 and bit 63 represents h8.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub struct Bitboard(u64);

impl Bitboard {
    pub const EMPTY: Self = Self(0);
    pub const FULL: Self = Self(u64::MAX);

    pub const fn new(bits: u64) -> Self {
        Self(bits)
    }

    pub const fn bits(self) -> u64 {
        self.0
    }

    pub const fn is_empty(self) -> bool {
        self.0 == 0
    }

    pub const fn contains(self, square: crate::Square) -> bool {
        (self.0 & (1_u64 << square.index())) != 0
    }

    pub fn insert(&mut self, square: crate::Square) {
        self.0 |= 1_u64 << square.index();
    }

    pub fn remove(&mut self, square: crate::Square) {
        self.0 &= !(1_u64 << square.index());
    }

    pub const fn count(self) -> u32 {
        self.0.count_ones()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Square;

    #[test]
    fn sets_and_clears_squares() {
        let mut board = Bitboard::EMPTY;
        let e4 = Square::from_algebraic("e4").unwrap();

        assert!(board.is_empty());
        board.insert(e4);
        assert!(board.contains(e4));
        assert_eq!(board.count(), 1);
        board.remove(e4);
        assert!(!board.contains(e4));
        assert_eq!(board.bits(), 0);
    }
}
