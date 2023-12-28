use crate::tile::{self, Tile};
use rand::seq::SliceRandom;
use rand::thread_rng;

pub struct DrawPile {
    pub tiles: Vec<Tile>,
}

pub const DUPLICATES_IN_PILE: u8 = 2;

impl DrawPile {
    pub fn new(shuffle: Option<bool>) -> Self {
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

        if shuffle.unwrap_or(true) {
            let mut rng = thread_rng();
            pile.tiles.shuffle(&mut rng);
        }

        pile
    }

    pub fn draw(&mut self) -> Option<Tile> {
        self.tiles.pop()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new() {
        let p = DrawPile::new(None);
        const NUMBER_PIECES_IN_RUMMIKUB: usize = 104;
        assert_eq!(p.tiles.len(), NUMBER_PIECES_IN_RUMMIKUB);

        let p2 = DrawPile::new(None);
        assert_ne!(p.tiles, p2.tiles);
    }
}
