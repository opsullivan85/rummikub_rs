use crate::tile::{self, Tile};

pub struct DrawPile {
    tiles: Vec<Tile>,
}

pub const DUPLICATES_IN_PILE: u8 = 2;

impl DrawPile {
    pub fn new() -> Self {
        let mut pile = DrawPile { tiles: Vec::new() };

        for _ in 0..DUPLICATES_IN_PILE {
            for num in 1..(tile::MAX_TILE_NUM + 1) {
                pile.tiles
                    .push(tile::Tile::new(tile::Color::Red, num).unwrap());
                pile.tiles
                    .push(tile::Tile::new(tile::Color::Black, num).unwrap());
                pile.tiles
                    .push(tile::Tile::new(tile::Color::Blue, num).unwrap());
                pile.tiles
                    .push(tile::Tile::new(tile::Color::Yellow, num).unwrap());
            }
        }

        pile
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new() {
        let p = DrawPile::new();
        const NUMBER_PIECES_IN_RUMMIKUB: usize = 104;
        assert_eq!(p.tiles.len(), NUMBER_PIECES_IN_RUMMIKUB);
    }
}
