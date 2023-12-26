// set: group, run
// use vec::with_capacity

use crate::piece::Piece;

pub struct Set {
    pieces: std::vec::Vec<Piece>,
}

impl Set {
    pub fn new(pieces: Option<std::vec::Vec<Piece>>) -> Self {
        let mut p: Vec<Piece> = pieces.unwrap_or_default();
        p.sort_unstable();
        Self { pieces: p }
    }

    pub fn add_piece(&mut self, piece: Piece) {
        let pos = self.pieces.binary_search(&piece).unwrap_or_else(|e| e);
        self.pieces.insert(pos, piece);
    }
}
