#[allow(dead_code)]
#[derive(PartialEq)]
pub enum Color {
    Blue,
    Red,
    Yellow,
    Black,
}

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

#[derive(PartialEq)]
pub struct Piece {
    pub color: Color,
    pub number: u8,
}

impl Piece {
    pub fn new(color: Color, number: u8) -> Result<Piece, &'static str> {
        if number >= 1 && number <= 13 {
            Ok(Piece { color, number })
        } else {
            Err("Invalid Piece Number")
        }
    }
}

impl std::fmt::Display for Piece {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}{}", self.color, self.number)
    }
}
