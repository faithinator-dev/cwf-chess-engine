use core::fmt;

use crate::{CastlingRights, Color, Piece, Position, Square};

/// An error encountered while parsing Forsyth-Edwards Notation.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum FenError {
    FieldCount,
    InvalidPlacement,
    InvalidSideToMove,
    InvalidCastlingRights,
    InvalidEnPassantSquare,
    InvalidHalfmoveClock,
    InvalidFullmoveNumber,
}

impl fmt::Display for FenError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let message = match self {
            Self::FieldCount => "FEN must contain exactly six fields",
            Self::InvalidPlacement => "invalid FEN piece placement",
            Self::InvalidSideToMove => "invalid FEN side-to-move field",
            Self::InvalidCastlingRights => "invalid FEN castling-rights field",
            Self::InvalidEnPassantSquare => "invalid FEN en-passant square",
            Self::InvalidHalfmoveClock => "invalid FEN halfmove clock",
            Self::InvalidFullmoveNumber => "invalid FEN fullmove number",
        };
        formatter.write_str(message)
    }
}

impl std::error::Error for FenError {}

impl Position {
    /// Returns the standard chess starting position.
    pub fn startpos() -> Self {
        Self::from_fen("rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1")
            .expect("the built-in starting FEN is valid")
    }

    /// Parses the six-field FEN representation.
    ///
    /// This validates FEN structure and field values, not full chess legality.
    pub fn from_fen(fen: &str) -> Result<Self, FenError> {
        let fields: Vec<&str> = fen.split_whitespace().collect();
        if fields.len() != 6 {
            return Err(FenError::FieldCount);
        }

        let mut position = Position::empty();
        let ranks: Vec<&str> = fields[0].split('/').collect();
        if ranks.len() != 8 {
            return Err(FenError::InvalidPlacement);
        }

        for (fen_rank, rank_text) in ranks.iter().enumerate() {
            let board_rank = 7_u8 - fen_rank as u8;
            let mut file = 0_u8;
            for character in rank_text.chars() {
                if let Some(empty_count) = character.to_digit(10) {
                    if !(1..=8).contains(&empty_count) || file + empty_count as u8 > 8 {
                        return Err(FenError::InvalidPlacement);
                    }
                    file += empty_count as u8;
                } else {
                    let piece =
                        Piece::from_fen_letter(character).ok_or(FenError::InvalidPlacement)?;
                    if file >= 8 {
                        return Err(FenError::InvalidPlacement);
                    }
                    let square = Square::from_index(board_rank * 8 + file)
                        .ok_or(FenError::InvalidPlacement)?;
                    position.set_piece(square, Some(piece));
                    file += 1;
                }
            }
            if file != 8 {
                return Err(FenError::InvalidPlacement);
            }
        }

        let side_to_move = match fields[1] {
            "w" => Color::White,
            "b" => Color::Black,
            _ => return Err(FenError::InvalidSideToMove),
        };

        position.set_side_to_move(side_to_move);

        let mut rights = CastlingRights::NONE;
        if fields[2] != "-" {
            let mut seen = 0_u8;
            for right in fields[2].chars() {
                let bit = match right {
                    'K' => 1,
                    'Q' => 2,
                    'k' => 4,
                    'q' => 8,
                    _ => return Err(FenError::InvalidCastlingRights),
                };
                if seen & bit != 0 {
                    return Err(FenError::InvalidCastlingRights);
                }
                seen |= bit;
            }
            rights = CastlingRights::new(seen).ok_or(FenError::InvalidCastlingRights)?;
        }
        position.set_castling_rights(rights);

        let en_passant_target = if fields[3] == "-" {
            None
        } else {
            let square =
                Square::from_algebraic(fields[3]).map_err(|_| FenError::InvalidEnPassantSquare)?;
            if square.rank() != 2 && square.rank() != 5 {
                return Err(FenError::InvalidEnPassantSquare);
            }
            Some(square)
        };

        position.set_en_passant_target(en_passant_target);

        let halfmove_clock = fields[4]
            .parse()
            .map_err(|_| FenError::InvalidHalfmoveClock)?;
        let fullmove_number = fields[5]
            .parse()
            .map_err(|_| FenError::InvalidFullmoveNumber)?;
        if fullmove_number == 0 {
            return Err(FenError::InvalidFullmoveNumber);
        }

        position.set_halfmove_clock(halfmove_clock);
        position.set_fullmove_number(fullmove_number);
        Ok(position)
    }

    /// Serializes the position using the standard six-field FEN format.
    pub fn to_fen(&self) -> String {
        let mut output = String::new();

        for rank in (0_u8..8).rev() {
            if rank != 7 {
                output.push('/');
            }
            let mut empty = 0_u8;
            for file in 0_u8..8 {
                let square = Square::from_index(rank * 8 + file).expect("board index");
                match self.piece_at(square) {
                    Some(piece) => {
                        if empty != 0 {
                            output.push(char::from(b'0' + empty));
                            empty = 0;
                        }
                        output.push(piece.fen_letter());
                    }
                    None => empty += 1,
                }
            }
            if empty != 0 {
                output.push(char::from(b'0' + empty));
            }
        }

        output.push_str(match self.side_to_move() {
            Color::White => " w ",
            Color::Black => " b ",
        });

        let rights = self.castling_rights();
        let mut castling = String::new();
        if rights.can_castle_king_side(Color::White) {
            castling.push('K');
        }
        if rights.can_castle_queen_side(Color::White) {
            castling.push('Q');
        }
        if rights.can_castle_king_side(Color::Black) {
            castling.push('k');
        }
        if rights.can_castle_queen_side(Color::Black) {
            castling.push('q');
        }
        if castling.is_empty() {
            output.push('-');
        } else {
            output.push_str(&castling);
        }

        output.push(' ');
        match self.en_passant_target() {
            Some(square) => output.push_str(&square.to_string()),
            None => output.push('-'),
        }
        output.push_str(&format!(
            " {} {}",
            self.halfmove_clock(),
            self.fullmove_number()
        ));
        output
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const START: &str = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1";

    #[test]
    fn starting_position_matches_standard_fen() {
        assert_eq!(Position::startpos().to_fen(), START);
    }

    #[test]
    fn fen_round_trips_position_state() {
        let fen = "r3k2r/8/8/3pP3/8/8/8/R3K2R b KQkq e6 17 42";
        let position = Position::from_fen(fen).unwrap();
        assert_eq!(position.to_fen(), fen);
        assert_eq!(Position::from_fen(&position.to_fen()).unwrap(), position);
    }

    #[test]
    fn rejects_malformed_fen_fields() {
        for fen in [
            "8/8/8/8/8/8/8/8 w - - 0",
            "8/8/8/8/8/8/8/7X w - - 0 1",
            "8/8/8/8/8/8/8/8 x - - 0 1",
            "8/8/8/8/8/8/8/8 w KK - 0 1",
            "8/8/8/8/8/8/8/8 w - e4 0 1",
            "8/8/8/8/8/8/8/8 w - - nope 1",
            "8/8/8/8/8/8/8/8 w - - 0 0",
        ] {
            assert!(Position::from_fen(fen).is_err(), "accepted {fen}");
        }
    }
}
