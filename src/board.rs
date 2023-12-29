use itertools::Itertools;

use crate::play::Play;
use crate::tile::Tile;

#[derive(Clone, Debug, PartialEq, Eq, Default, Hash)]
pub struct Board {
    pub plays: Vec<Play>,
}

impl std::fmt::Display for Board {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut s = String::new();
        s.push_str("Board:\n");
        for play in self.plays.iter() {
            s.push_str(&format!("\t{}\n", play));
        }
        write!(f, "{}", s)
    }
}

impl Board {
    pub fn new() -> Self {
        Self {
            ..Default::default()
        }
    }

    pub fn add_play(&mut self, play: Play) {
        self.plays.push(play);
    }

    pub fn is_valid(&self) -> bool {
        self.plays.iter().all(|play| play.is_valid(None))
    }

    fn get_places_for_tile(&self, tile: &Tile) -> Vec<usize> {
        let mut places: Vec<usize> = Vec::new();
        for (i, play) in self.plays.iter().enumerate() {
            if play.can_add_tile(tile) {
                places.push(i);
            }
        }
        places
    }

    fn add_tile(&mut self, tile: Tile, i: usize) {
        self.plays[i].add_tile(tile)
    }

    pub fn get_neighbors(&self, tile: &Tile) -> Vec<Board> {
        let mut neighbors: Vec<Board> = Vec::new();
        for i in self.get_places_for_tile(tile) {
            let mut new_board = self.clone();
            new_board.add_tile(tile.clone(), i);
            neighbors.push(new_board);
        }
        neighbors
    }

    pub fn get_num_partial_plays(&self) -> usize {
        self.plays
            .iter()
            .filter(|play| !play.is_valid(None))
            .count()
    }

    pub fn is_subset(&self, other: &Board) -> bool {
        if self.plays.iter().any(|play| play.tiles.len() == 1) {
            return false;
        }
        let unique_plays = self.plays.iter().filter(|play| !other.plays.contains(play));
        let mut has_unique = false;

        for play in unique_plays {
            has_unique = true;
            match other
                .plays
                .iter()
                .position(|o| o.tiles.iter().contains(play.tiles.first().unwrap()))
            {
                Some(pos) => {
                    if play
                        .tiles
                        .iter()
                        .all(|tile| other.plays[pos].tiles.contains(tile))
                    {
                        return true;
                    }
                }
                None => continue,
            }
        }
        // If there were unique plays, but none of them were subsets, then
        // this board is not a subset
        if has_unique {
            return false;
        }
        // If there were no unique plays, then this board is a subset
        return true;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tile;

    #[test]
    fn new_board() {
        let b = Board::new();
        assert_eq!(b.plays.len(), 0);
    }

    #[test]
    fn add_play() {
        let mut b = Board::new();
        let mut p = Play::new(None);
        p.add_tile(Tile::new(tile::Color::Black, 1).unwrap());
        p.add_tile(Tile::new(tile::Color::Black, 2).unwrap());
        p.add_tile(Tile::new(tile::Color::Black, 3).unwrap());
        b.add_play(p.clone());
        assert_eq!(b.plays.len(), 1);
        assert_eq!(b.plays[0], p);
        assert_eq!(b.get_num_partial_plays(), 0);

        let mut p2 = Play::new(None);
        p2.add_tile(Tile::new(tile::Color::Black, 1).unwrap());
        p2.add_tile(Tile::new(tile::Color::Black, 2).unwrap());
        b.add_play(p2.clone());
        assert_eq!(b.plays.len(), 2);
        assert_eq!(b.plays[1], p2);
        assert_eq!(b.get_num_partial_plays(), 1);
    }

    #[test]
    fn is_valid() {
        let mut b = Board::new();
        let mut p = Play::new(None);
        p.add_tile(Tile::new(tile::Color::Black, 1).unwrap());
        p.add_tile(Tile::new(tile::Color::Black, 2).unwrap());
        p.add_tile(Tile::new(tile::Color::Black, 3).unwrap());
        b.add_play(p);
        assert_eq!(b.is_valid(), true);

        let mut p2 = Play::new(None);
        p2.add_tile(Tile::new(tile::Color::Black, 1).unwrap());
        p2.add_tile(Tile::new(tile::Color::Black, 2).unwrap());
        b.add_play(p2);
        assert_eq!(b.is_valid(), false);
    }

    #[test]
    fn get_places_for_tile() {
        let mut b = Board::new();
        let mut p = Play::new(None);
        p.add_tile(Tile::new(tile::Color::Black, 1).unwrap());
        p.add_tile(Tile::new(tile::Color::Black, 2).unwrap());
        p.add_tile(Tile::new(tile::Color::Black, 3).unwrap());
        b.add_play(p);
        assert_eq!(
            b.get_places_for_tile(&Tile::new(tile::Color::Black, 4).unwrap()),
            vec![0]
        );
        assert_eq!(
            b.get_places_for_tile(&Tile::new(tile::Color::Black, 1).unwrap()),
            vec![]
        );

        let mut b = Board::new();
        let mut p = Play::new(None);
        p.add_tile(Tile::new(tile::Color::Black, 1).unwrap());
        p.add_tile(Tile::new(tile::Color::Black, 2).unwrap());
        b.add_play(p);
        assert_eq!(
            b.get_places_for_tile(&Tile::new(tile::Color::Black, 3).unwrap()),
            vec![0]
        );
        assert_eq!(
            b.get_places_for_tile(&Tile::new(tile::Color::Black, 4).unwrap()),
            vec![]
        );
    }

    #[test]
    fn add_tile() {
        let mut b = Board::new();
        let mut p = Play::new(None);
        p.add_tile(Tile::new(tile::Color::Black, 1).unwrap());
        p.add_tile(Tile::new(tile::Color::Black, 2).unwrap());
        p.add_tile(Tile::new(tile::Color::Black, 4).unwrap());
        b.add_play(p);
        assert_eq!(b.plays[0].tiles.len(), 3);
        assert_eq!(
            b.plays[0].tiles[0],
            Tile::new(tile::Color::Black, 1).unwrap()
        );
        assert_eq!(
            b.plays[0].tiles[1],
            Tile::new(tile::Color::Black, 2).unwrap()
        );
        assert_eq!(
            b.plays[0].tiles[2],
            Tile::new(tile::Color::Black, 4).unwrap()
        );

        b.add_tile(Tile::new(tile::Color::Black, 3).unwrap(), 0);
        assert_eq!(b.plays[0].tiles.len(), 4);
        assert_eq!(
            b.plays[0].tiles[0],
            Tile::new(tile::Color::Black, 1).unwrap()
        );
        assert_eq!(
            b.plays[0].tiles[1],
            Tile::new(tile::Color::Black, 2).unwrap()
        );
        assert_eq!(
            b.plays[0].tiles[2],
            Tile::new(tile::Color::Black, 3).unwrap()
        );
        assert_eq!(
            b.plays[0].tiles[3],
            Tile::new(tile::Color::Black, 4).unwrap()
        );
    }

    #[test]
    fn get_neighbors() {
        let mut b = Board::new();
        let mut p = Play::new(None);
        p.add_tile(Tile::new(tile::Color::Black, 1).unwrap());
        p.add_tile(Tile::new(tile::Color::Black, 2).unwrap());
        p.add_tile(Tile::new(tile::Color::Black, 4).unwrap());
        b.add_play(p);
        assert_eq!(
            b.get_neighbors(&Tile::new(tile::Color::Black, 3).unwrap())
                .len(),
            1
        );
        assert_eq!(
            b.get_neighbors(&Tile::new(tile::Color::Black, 5).unwrap())
                .len(),
            0
        );

        let mut b = Board::new();
        let mut p = Play::new(None);
        p.add_tile(Tile::new(tile::Color::Black, 1).unwrap());
        p.add_tile(Tile::new(tile::Color::Black, 2).unwrap());
        b.add_play(p);
        assert_eq!(
            b.get_neighbors(&Tile::new(tile::Color::Black, 3).unwrap())
                .len(),
            1
        );
        assert_eq!(
            b.get_neighbors(&Tile::new(tile::Color::Black, 4).unwrap())
                .len(),
            0
        );
    }

    #[test]
    fn is_subset() {
        let mut b123 = Board::new();
        let mut p123 = Play::new(None);
        p123.add_tile(Tile::new(tile::Color::Black, 1).unwrap());
        p123.add_tile(Tile::new(tile::Color::Black, 2).unwrap());
        p123.add_tile(Tile::new(tile::Color::Black, 3).unwrap());
        b123.add_play(p123);

        let b2 = b123.clone();

        assert_eq!(b123.is_subset(&b2), true);
        assert_eq!(b2.is_subset(&b123), true);

        let mut b1234 = b123.clone();
        b1234.plays[0].add_tile(Tile::new(tile::Color::Black, 4).unwrap());

        assert_eq!(b123.is_subset(&b1234), true);
        assert_eq!(b1234.is_subset(&b123), false);

        let mut b1 = Board::new();
        let mut p1 = Play::new(None);
        p1.add_tile(Tile::new(tile::Color::Black, 1).unwrap());
        b1.add_play(p1);

        assert_eq!(b1.is_subset(&b123), false);
        assert_eq!(b123.is_subset(&b1), false);
    }
}
