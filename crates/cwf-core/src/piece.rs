/// The side that owns a chess piece.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum Color {
    White,
    Black,
}

impl Color {
    pub const fn opposite(self) -> Self {
        match self {
            Self::White => Self::Black,
            Self::Black => Self::White,
        }
    }
}

/// The kind of chess piece, independent of its colour.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum PieceKind {
    Pawn,
    Knight,
    Bishop,
    Rook,
    Queen,
    King,
}

impl PieceKind {
    pub const ALL: [Self; 6] = [
        Self::Pawn,
        Self::Knight,
        Self::Bishop,
        Self::Rook,
        Self::Queen,
        Self::King,
    ];

    pub const fn fen_letter(self, color: Color) -> char {
        let letter = match self {
            Self::Pawn => 'p',
            Self::Knight => 'n',
            Self::Bishop => 'b',
            Self::Rook => 'r',
            Self::Queen => 'q',
            Self::King => 'k',
        };

        match color {
            Color::White => letter.to_ascii_uppercase(),
            Color::Black => letter,
        }
    }

    pub const fn from_fen_letter(letter: char) -> Option<(Color, Self)> {
        let color = if letter.is_ascii_uppercase() {
            Color::White
        } else if letter.is_ascii_lowercase() {
            Color::Black
        } else {
            return None;
        };

        let kind = match letter.to_ascii_lowercase() {
            'p' => Self::Pawn,
            'n' => Self::Knight,
            'b' => Self::Bishop,
            'r' => Self::Rook,
            'q' => Self::Queen,
            'k' => Self::King,
            _ => return None,
        };

        Some((color, kind))
    }
}

/// A coloured chess piece.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct Piece {
    color: Color,
    kind: PieceKind,
}

impl Piece {
    pub const fn new(color: Color, kind: PieceKind) -> Self {
        Self { color, kind }
    }

    pub const fn color(self) -> Color {
        self.color
    }

    pub const fn kind(self) -> PieceKind {
        self.kind
    }

    pub const fn from_fen_letter(letter: char) -> Option<Self> {
        match PieceKind::from_fen_letter(letter) {
            Some((color, kind)) => Some(Self::new(color, kind)),
            None => None,
        }
    }

    pub const fn fen_letter(self) -> char {
        self.kind.fen_letter(self.color)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fen_letters_preserve_piece_colour() {
        assert_eq!(Piece::from_fen_letter('Q').unwrap().fen_letter(), 'Q');
        assert_eq!(Piece::from_fen_letter('n').unwrap().fen_letter(), 'n');
        assert_eq!(Piece::from_fen_letter('x'), None);
    }

    #[test]
    fn colours_are_opposites() {
        assert_eq!(Color::White.opposite(), Color::Black);
        assert_eq!(Color::Black.opposite(), Color::White);
    }
}
