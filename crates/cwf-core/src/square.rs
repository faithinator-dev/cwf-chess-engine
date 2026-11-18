use core::fmt;

/// A square on the chessboard, indexed from a1 = 0 to h8 = 63.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct Square(u8);

/// Returned when a string is not a valid algebraic square.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SquareParseError;

impl Square {
    pub const COUNT: usize = 64;

    pub const fn from_index(index: u8) -> Option<Self> {
        if index < 64 {
            Some(Self(index))
        } else {
            None
        }
    }

    pub const fn index(self) -> u8 {
        self.0
    }

    pub const fn file(self) -> u8 {
        self.0 % 8
    }

    pub const fn rank(self) -> u8 {
        self.0 / 8
    }

    pub fn from_algebraic(value: &str) -> Result<Self, SquareParseError> {
        let bytes = value.as_bytes();
        if bytes.len() != 2 {
            return Err(SquareParseError);
        }

        let file = bytes[0].to_ascii_lowercase();
        let rank = bytes[1];
        if !(b'a'..=b'h').contains(&file) || !(b'1'..=b'8').contains(&rank) {
            return Err(SquareParseError);
        }

        let file_index = file - b'a';
        let rank_index = rank - b'1';
        Ok(Self(rank_index * 8 + file_index))
    }
}

impl fmt::Display for Square {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let file = char::from(b'a' + self.file());
        let rank = char::from(b'1' + self.rank());
        write!(formatter, "{file}{rank}")
    }
}

impl fmt::Display for SquareParseError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("invalid chess square; expected a1 through h8")
    }
}

impl std::error::Error for SquareParseError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_algebraic_squares_to_indices() {
        assert_eq!(Square::from_algebraic("a1").unwrap().index(), 0);
        assert_eq!(Square::from_algebraic("h1").unwrap().index(), 7);
        assert_eq!(Square::from_algebraic("a8").unwrap().index(), 56);
        assert_eq!(Square::from_algebraic("h8").unwrap().index(), 63);
    }

    #[test]
    fn round_trips_every_square() {
        for index in 0..64 {
            let square = Square::from_index(index).unwrap();
            assert_eq!(Square::from_algebraic(&square.to_string()), Ok(square));
        }
    }

    #[test]
    fn rejects_invalid_squares() {
        for value in ["", "a0", "i4", "e9", "e22", "zz"] {
            assert!(Square::from_algebraic(value).is_err());
        }
        assert!(Square::from_index(64).is_none());
    }
}
