use crate::tile::Tile;
use std::collections::HashMap;

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Play {
    pub tiles: std::vec::Vec<Tile>,
}

pub const MIN_COLLECTION_SIZE: u32 = 3;

impl std::fmt::Display for Play {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut s = String::new();

        if self.tiles.len() == 0 {
            s.push_str("Empty Play");
        } else if self.is_valid_run(false) {
            s.push_str("Run: ");
        } else if self.is_valid_group(false) {
            s.push_str("Group: ");
        } else {
            s.push_str("Invalid Play: ");
        }

        for tile in self.tiles.iter() {
            s.push_str(&format!("{} ", tile));
        }
        write!(f, "{}", s)
    }
}

impl Play {
    pub fn new(tiles: Option<std::vec::Vec<Tile>>) -> Self {
        let mut p: Vec<Tile> = tiles.unwrap_or_default();
        p.sort_unstable();
        Self { tiles: p }
    }

    pub fn add_tile(&mut self, tile: Tile) {
        let pos = self.tiles.binary_search(&tile).unwrap_or_else(|e| e);
        self.tiles.insert(pos, tile);
    }

    pub fn can_add_tile(&self, tile: &Tile) -> bool {
        let mut new_set: Play = self.clone();
        new_set.add_tile(tile.clone());
        return new_set.is_valid(Some(true));
    }

    pub fn is_valid(&self, allow_partial: Option<bool>) -> bool {
        let partials_allowed = allow_partial.unwrap_or(false);
        return self.is_valid_run(partials_allowed) || self.is_valid_group(partials_allowed);
    }

    fn is_valid_run(&self, allow_partial: bool) -> bool {
        if !allow_partial && self.tiles.len() < MIN_COLLECTION_SIZE.try_into().unwrap() {
            return false;
        }

        let same_color = self
            .tiles
            .iter()
            .all(|tile| tile.color == self.tiles[0].color);
        if !same_color {
            return false;
        }

        let consecutive = self
            .tiles
            .windows(2)
            .all(|pair| pair[0].number + 1 == pair[1].number);
        return consecutive;
    }

    fn is_valid_group(&self, allow_partial: bool) -> bool {
        if !allow_partial && self.tiles.len() < MIN_COLLECTION_SIZE.try_into().unwrap() {
            return false;
        }

        let all_same_number = self
            .tiles
            .iter()
            .all(|tile| tile.number == self.tiles[0].number);
        if !all_same_number {
            return false;
        }

        let mut colors_count: HashMap<Tile, u32> = HashMap::new();
        for tile in self.tiles.iter() {
            *colors_count.entry(tile.clone()).or_insert(0) += 1
        }

        let no_duplicate_colors = colors_count.values().all(|num| *num == 0 || *num == 1);
        return no_duplicate_colors;
    }
}

#[cfg(test)]
mod tests {

    use super::*;
    use crate::tile::Color;

    #[test]
    fn new() {
        let mut p: Vec<Tile> = Vec::new();
        p.push(Tile::new(Color::Black, 1).unwrap());
        p.push(Tile::new(Color::Black, 3).unwrap());
        p.push(Tile::new(Color::Black, 2).unwrap());
        let s = Play::new(Some(p));
        assert_eq!(s.tiles.len(), 3);
        assert_eq!(s.tiles[0], Tile::new(Color::Black, 1).unwrap());
        assert_eq!(s.tiles[1], Tile::new(Color::Black, 2).unwrap());
        assert_eq!(s.tiles[2], Tile::new(Color::Black, 3).unwrap());
    }

    #[test]
    fn add_tile() {
        let mut s = Play::new(None);
        s.add_tile(Tile::new(Color::Black, 1).unwrap());
        s.add_tile(Tile::new(Color::Black, 3).unwrap());
        s.add_tile(Tile::new(Color::Black, 2).unwrap());
        assert_eq!(s.tiles.len(), 3);
        assert_eq!(s.tiles[0], Tile::new(Color::Black, 1).unwrap());
        assert_eq!(s.tiles[1], Tile::new(Color::Black, 2).unwrap());
        assert_eq!(s.tiles[2], Tile::new(Color::Black, 3).unwrap());
    }

    #[test]
    fn is_valid_straight() {
        // good
        let mut p: Vec<Tile> = Vec::new();
        p.push(Tile::new(Color::Black, 1).unwrap());
        p.push(Tile::new(Color::Black, 2).unwrap());
        p.push(Tile::new(Color::Black, 3).unwrap());
        let s = Play::new(Some(p));
        assert_eq!(s.is_valid_run(false), true);

        // non-consecutive
        let mut p: Vec<Tile> = Vec::new();
        p.push(Tile::new(Color::Black, 1).unwrap());
        p.push(Tile::new(Color::Black, 3).unwrap());
        p.push(Tile::new(Color::Black, 5).unwrap());
        let s = Play::new(Some(p));
        assert_eq!(s.is_valid_run(false), false);

        // different colors
        let mut p: Vec<Tile> = Vec::new();
        p.push(Tile::new(Color::Black, 1).unwrap());
        p.push(Tile::new(Color::Red, 2).unwrap());
        p.push(Tile::new(Color::Black, 3).unwrap());
        let s = Play::new(Some(p));
        assert_eq!(s.is_valid_run(false), false);

        // empty
        let s = Play::new(None);
        assert_eq!(s.is_valid_run(false), false);
    }

    #[test]
    fn is_valid_group() {
        // good
        let mut p: Vec<Tile> = Vec::new();
        p.push(Tile::new(Color::Black, 1).unwrap());
        p.push(Tile::new(Color::Red, 1).unwrap());
        p.push(Tile::new(Color::Blue, 1).unwrap());
        let s = Play::new(Some(p));
        assert_eq!(s.is_valid_group(false), true);

        // empty
        let s = Play::new(None);
        assert_eq!(s.is_valid_group(false), false);

        // same color
        let mut p: Vec<Tile> = Vec::new();
        p.push(Tile::new(Color::Black, 1).unwrap());
        p.push(Tile::new(Color::Black, 1).unwrap());
        p.push(Tile::new(Color::Black, 1).unwrap());
        let s = Play::new(Some(p));
        assert_eq!(s.is_valid_group(false), false);

        // not enough
        let mut p: Vec<Tile> = Vec::new();
        p.push(Tile::new(Color::Black, 1).unwrap());
        p.push(Tile::new(Color::Red, 1).unwrap());
        let s = Play::new(Some(p));
        assert_eq!(s.is_valid_group(false), false);

        // duplicate color, not same number
        let mut p: Vec<Tile> = Vec::new();
        p.push(Tile::new(Color::Black, 1).unwrap());
        p.push(Tile::new(Color::Black, 2).unwrap());
        p.push(Tile::new(Color::Black, 3).unwrap());
        let s = Play::new(Some(p));
        assert_eq!(s.is_valid_group(false), false);

        // good colors, not same number
        let mut p: Vec<Tile> = Vec::new();
        p.push(Tile::new(Color::Black, 1).unwrap());
        p.push(Tile::new(Color::Red, 2).unwrap());
        p.push(Tile::new(Color::Blue, 3).unwrap());
        let s = Play::new(Some(p));
        assert_eq!(s.is_valid_group(false), false);
    }

    #[test]
    fn is_valid() {
        // good run
        let mut p: Vec<Tile> = Vec::new();
        p.push(Tile::new(Color::Black, 1).unwrap());
        p.push(Tile::new(Color::Black, 2).unwrap());
        p.push(Tile::new(Color::Black, 3).unwrap());
        let s = Play::new(Some(p));
        assert_eq!(s.is_valid(None), true);

        // good group
        let mut p: Vec<Tile> = Vec::new();
        p.push(Tile::new(Color::Black, 1).unwrap());
        p.push(Tile::new(Color::Red, 1).unwrap());
        p.push(Tile::new(Color::Blue, 1).unwrap());
        let s = Play::new(Some(p));
        assert_eq!(s.is_valid(None), true);

        // empty
        let s = Play::new(None);
        assert_eq!(s.is_valid(None), false);

        // bad
        let mut p: Vec<Tile> = Vec::new();
        p.push(Tile::new(Color::Black, 1).unwrap());
        p.push(Tile::new(Color::Blue, 3).unwrap());
        p.push(Tile::new(Color::Red, 5).unwrap());
        let s = Play::new(Some(p));
        assert_eq!(s.is_valid(None), false);
    }

    #[test]
    fn can_add_tile() {
        // good run
        let mut s = Play::new(None);
        s.add_tile(Tile::new(Color::Black, 1).unwrap());
        s.add_tile(Tile::new(Color::Black, 2).unwrap());
        s.add_tile(Tile::new(Color::Black, 3).unwrap());
        assert_eq!(s.can_add_tile(&Tile::new(Color::Black, 4).unwrap()), true);

        // good group
        let mut s = Play::new(None);
        s.add_tile(Tile::new(Color::Black, 1).unwrap());
        s.add_tile(Tile::new(Color::Red, 1).unwrap());
        s.add_tile(Tile::new(Color::Blue, 1).unwrap());
        assert_eq!(s.can_add_tile(&Tile::new(Color::Yellow, 1).unwrap()), true);

        // good run, short
        let mut s = Play::new(None);
        s.add_tile(Tile::new(Color::Black, 1).unwrap());
        s.add_tile(Tile::new(Color::Black, 2).unwrap());
        assert_eq!(s.can_add_tile(&Tile::new(Color::Black, 3).unwrap()), true);

        // good group, short
        let mut s = Play::new(None);
        s.add_tile(Tile::new(Color::Black, 1).unwrap());
        s.add_tile(Tile::new(Color::Red, 1).unwrap());
        assert_eq!(s.can_add_tile(&Tile::new(Color::Yellow, 1).unwrap()), true);

        // empty
        let s = Play::new(None);
        assert_eq!(s.can_add_tile(&Tile::new(Color::Yellow, 1).unwrap()), true);

        // bad
        let mut s = Play::new(None);
        s.add_tile(Tile::new(Color::Black, 1).unwrap());
        s.add_tile(Tile::new(Color::Blue, 3).unwrap());
        s.add_tile(Tile::new(Color::Red, 5).unwrap());
        assert_eq!(s.can_add_tile(&Tile::new(Color::Yellow, 1).unwrap()), false);
    }
}
