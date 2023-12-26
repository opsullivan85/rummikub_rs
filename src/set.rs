use crate::piece::Piece;
use std::collections::HashMap;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Set {
    pieces: std::vec::Vec<Piece>,
}

static MIN_COLLECTION_SIZE: u32 = 3;

impl Set {
    pub fn new(pieces: Option<std::vec::Vec<Piece>>) -> Self {
        let mut p: Vec<Piece> = pieces.unwrap_or_default();
        p.sort_unstable();
        Self { pieces: p }
    }

    pub fn add_piece(&mut self, piece: &Piece) {
        let pos = self.pieces.binary_search(piece).unwrap_or_else(|e| e);
        self.pieces.insert(pos, piece.clone());
    }

    pub fn can_add_piece(&self, piece: &Piece) -> bool {
        let mut new_set: Set = self.clone();
        new_set.add_piece(piece);
        return new_set.is_valid();
    }

    pub fn is_valid(&self) -> bool {
        return self.is_valid_run() || self.is_valid_group();
    }

    pub fn is_valid_run(&self) -> bool {
        if self.pieces.len() < MIN_COLLECTION_SIZE.try_into().unwrap() {
            return false;
        }

        let same_color = self
            .pieces
            .iter()
            .all(|piece| piece.color == self.pieces[0].color);
        if !same_color {
            return false;
        }

        let consecutive = self
            .pieces
            .windows(2)
            .all(|pair| pair[0].number + 1 == pair[1].number);
        return consecutive;
    }

    pub fn is_valid_group(&self) -> bool {
        if self.pieces.len() < MIN_COLLECTION_SIZE.try_into().unwrap() {
            return false;
        }

        let all_same_number = self
            .pieces
            .iter()
            .all(|piece| piece.number == self.pieces[0].number);
        if !all_same_number {
            return false;
        }

        let mut colors_count: HashMap<Piece, u32> = HashMap::new();
        for piece in self.pieces.iter() {
            *colors_count.entry(piece.clone()).or_insert(0) += 1
        }

        let no_duplicate_colors = colors_count.values().all(|num| *num == 0 || *num == 1);
        return no_duplicate_colors;
    }
}

#[cfg(test)]
mod tests {

    use super::*;
    use crate::piece::Color;

    #[test]
    fn new() {
        let mut p: Vec<Piece> = Vec::new();
        p.push(Piece::new(Color::Black, 1).unwrap());
        p.push(Piece::new(Color::Black, 3).unwrap());
        p.push(Piece::new(Color::Black, 2).unwrap());
        let s = Set::new(Some(p));
        assert_eq!(s.pieces.len(), 3);
        assert_eq!(s.pieces[0], Piece::new(Color::Black, 1).unwrap());
        assert_eq!(s.pieces[1], Piece::new(Color::Black, 2).unwrap());
        assert_eq!(s.pieces[2], Piece::new(Color::Black, 3).unwrap());
    }

    #[test]
    fn add_piece() {
        let mut s = Set::new(None);
        s.add_piece(&Piece::new(Color::Black, 1).unwrap());
        s.add_piece(&Piece::new(Color::Black, 3).unwrap());
        s.add_piece(&Piece::new(Color::Black, 2).unwrap());
        assert_eq!(s.pieces.len(), 3);
        assert_eq!(s.pieces[0], Piece::new(Color::Black, 1).unwrap());
        assert_eq!(s.pieces[1], Piece::new(Color::Black, 2).unwrap());
        assert_eq!(s.pieces[2], Piece::new(Color::Black, 3).unwrap());
    }

    #[test]
    fn is_valid_straight() {
        // good
        let mut p: Vec<Piece> = Vec::new();
        p.push(Piece::new(Color::Black, 1).unwrap());
        p.push(Piece::new(Color::Black, 2).unwrap());
        p.push(Piece::new(Color::Black, 3).unwrap());
        let s = Set::new(Some(p));
        assert_eq!(s.is_valid_run(), true);

        // non-consecutive
        let mut p: Vec<Piece> = Vec::new();
        p.push(Piece::new(Color::Black, 1).unwrap());
        p.push(Piece::new(Color::Black, 3).unwrap());
        p.push(Piece::new(Color::Black, 5).unwrap());
        let s = Set::new(Some(p));
        assert_eq!(s.is_valid_run(), false);

        // different colors
        let mut p: Vec<Piece> = Vec::new();
        p.push(Piece::new(Color::Black, 1).unwrap());
        p.push(Piece::new(Color::Red, 2).unwrap());
        p.push(Piece::new(Color::Black, 3).unwrap());
        let s = Set::new(Some(p));
        assert_eq!(s.is_valid_run(), false);

        // empty
        let s = Set::new(None);
        assert_eq!(s.is_valid_run(), false);
    }

    #[test]
    fn is_valid_group() {
        // good
        let mut p: Vec<Piece> = Vec::new();
        p.push(Piece::new(Color::Black, 1).unwrap());
        p.push(Piece::new(Color::Red, 1).unwrap());
        p.push(Piece::new(Color::Blue, 1).unwrap());
        let s = Set::new(Some(p));
        assert_eq!(s.is_valid_group(), true);

        // empty
        let s = Set::new(None);
        assert_eq!(s.is_valid_group(), false);

        // same color
        let mut p: Vec<Piece> = Vec::new();
        p.push(Piece::new(Color::Black, 1).unwrap());
        p.push(Piece::new(Color::Black, 1).unwrap());
        p.push(Piece::new(Color::Black, 1).unwrap());
        let s = Set::new(Some(p));
        assert_eq!(s.is_valid_group(), false);

        // not enough
        let mut p: Vec<Piece> = Vec::new();
        p.push(Piece::new(Color::Black, 1).unwrap());
        p.push(Piece::new(Color::Red, 1).unwrap());
        let s = Set::new(Some(p));
        assert_eq!(s.is_valid_group(), false);

        // duplicate color, not same number
        let mut p: Vec<Piece> = Vec::new();
        p.push(Piece::new(Color::Black, 1).unwrap());
        p.push(Piece::new(Color::Black, 2).unwrap());
        p.push(Piece::new(Color::Black, 3).unwrap());
        let s = Set::new(Some(p));
        assert_eq!(s.is_valid_group(), false);

        // good colors, not same number
        let mut p: Vec<Piece> = Vec::new();
        p.push(Piece::new(Color::Black, 1).unwrap());
        p.push(Piece::new(Color::Red, 2).unwrap());
        p.push(Piece::new(Color::Blue, 3).unwrap());
        let s = Set::new(Some(p));
        assert_eq!(s.is_valid_group(), false);
    }

    #[test]
    fn is_valid() {
        // good run
        let mut p: Vec<Piece> = Vec::new();
        p.push(Piece::new(Color::Black, 1).unwrap());
        p.push(Piece::new(Color::Black, 2).unwrap());
        p.push(Piece::new(Color::Black, 3).unwrap());
        let s = Set::new(Some(p));
        assert_eq!(s.is_valid(), true);

        // good group
        let mut p: Vec<Piece> = Vec::new();
        p.push(Piece::new(Color::Black, 1).unwrap());
        p.push(Piece::new(Color::Red, 1).unwrap());
        p.push(Piece::new(Color::Blue, 1).unwrap());
        let s = Set::new(Some(p));
        assert_eq!(s.is_valid(), true);

        // empty
        let s = Set::new(None);
        assert_eq!(s.is_valid(), false);

        // bad
        let mut p: Vec<Piece> = Vec::new();
        p.push(Piece::new(Color::Black, 1).unwrap());
        p.push(Piece::new(Color::Blue, 3).unwrap());
        p.push(Piece::new(Color::Red, 5).unwrap());
        let s = Set::new(Some(p));
        assert_eq!(s.is_valid(), false);
    }

    #[test]
    fn can_add_piece() {
        // good run
        let mut s = Set::new(None);
        s.add_piece(&Piece::new(Color::Black, 1).unwrap());
        s.add_piece(&Piece::new(Color::Black, 2).unwrap());
        s.add_piece(&Piece::new(Color::Black, 3).unwrap());
        assert_eq!(s.can_add_piece(&Piece::new(Color::Black, 4).unwrap()), true);

        // good group
        let mut s = Set::new(None);
        s.add_piece(&Piece::new(Color::Black, 1).unwrap());
        s.add_piece(&Piece::new(Color::Red, 1).unwrap());
        s.add_piece(&Piece::new(Color::Blue, 1).unwrap());
        assert_eq!(
            s.can_add_piece(&Piece::new(Color::Yellow, 1).unwrap()),
            true
        );

        // good run, short
        let mut s = Set::new(None);
        s.add_piece(&Piece::new(Color::Black, 1).unwrap());
        s.add_piece(&Piece::new(Color::Black, 2).unwrap());
        assert_eq!(s.can_add_piece(&Piece::new(Color::Black, 3).unwrap()), true);

        // good group, short
        let mut s = Set::new(None);
        s.add_piece(&Piece::new(Color::Black, 1).unwrap());
        s.add_piece(&Piece::new(Color::Red, 1).unwrap());
        assert_eq!(
            s.can_add_piece(&Piece::new(Color::Yellow, 1).unwrap()),
            true
        );

        // empty
        let s = Set::new(None);
        assert_eq!(
            s.can_add_piece(&Piece::new(Color::Yellow, 1).unwrap()),
            false
        );

        // bad
        let mut s = Set::new(None);
        s.add_piece(&Piece::new(Color::Black, 1).unwrap());
        s.add_piece(&Piece::new(Color::Blue, 3).unwrap());
        s.add_piece(&Piece::new(Color::Red, 5).unwrap());
        assert_eq!(
            s.can_add_piece(&Piece::new(Color::Yellow, 1).unwrap()),
            false
        );
    }
}
