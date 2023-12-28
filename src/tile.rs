#[derive(PartialEq, Eq, Hash, PartialOrd, Ord, Debug, Clone)]
pub enum Color {
    Blue,
    Red,
    Yellow,
    Black,
}

pub const MAX_TILE_NUM: u8 = 13;

impl std::fmt::Display for Color {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let s: &'static str = match self {
            Color::Blue => "Blue",
            Color::Red => "Red",
            Color::Yellow => "Yellow",
            Color::Black => "Black",
        };
        write!(f, "{}", s)
    }
}

#[derive(PartialEq, Eq, Hash, Debug, Clone)]
pub struct Tile {
    pub color: Color,
    pub number: u8,
}

impl Tile {
    pub fn new(color: Color, number: u8) -> Result<Self, &'static str> {
        if number >= 1 && number <= MAX_TILE_NUM {
            Ok(Self { color, number })
        } else {
            Err("Invalid Piece Number")
        }
    }
}

impl std::fmt::Display for Tile {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}{}", self.color, self.number)
    }
}

impl PartialOrd for Tile {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Tile {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.color
            .cmp(&other.color)
            .then_with(|| self.number.cmp(&other.number))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn color_display() {
        assert_eq!(format!("{}", Color::Black), "Black");
        assert_eq!(format!("{}", Color::Blue), "Blue");
        assert_eq!(format!("{}", Color::Yellow), "Yellow");
        assert_eq!(format!("{}", Color::Red), "Red");
    }

    #[test]
    fn piece_new() {
        // invalid pieces
        assert_eq!(
            Tile::new(Color::Black, 0).unwrap_err(),
            "Invalid Piece Number"
        );
        assert_eq!(
            Tile::new(Color::Black, 14).unwrap_err(),
            "Invalid Piece Number"
        );

        // valid piece
        assert_eq!(
            Tile::new(Color::Black, 10).unwrap(),
            Tile {
                color: Color::Black,
                number: 10
            }
        )
    }

    #[test]
    fn piece_display() {
        assert_eq!(
            format!("{}", Tile::new(Color::Black, 10).unwrap()),
            "Black10"
        );
    }

    #[test]
    fn piece_cmp() {
        assert_eq!(
            Tile::new(Color::Black, 10).unwrap(),
            Tile::new(Color::Black, 10).unwrap()
        );
        assert!(Tile::new(Color::Black, 10).unwrap() < Tile::new(Color::Black, 11).unwrap());
        assert!(Tile::new(Color::Blue, 10).unwrap() < Tile::new(Color::Black, 10).unwrap());
    }
}
