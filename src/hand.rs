use crate::board::Board;
use crate::board_solver;
use crate::draw_pile::DrawPile;
use crate::tile::Tile;
use itertools::Itertools;
use std::cell::RefCell;
use std::cmp::min;
use std::rc::Rc;

pub struct Hand {
    pub tiles: Vec<Tile>,
}

impl std::fmt::Display for Hand {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let sorted = self.tiles.iter().sorted();
        let mut s = String::new();
        s.push_str("Hand: ");
        for tile in sorted {
            s.push_str(&format!("{} ", tile));
        }
        write!(f, "{}", s)
    }
}

impl Hand {
    pub fn new(tiles: Option<std::vec::Vec<Tile>>) -> Self {
        let p: Vec<Tile> = tiles.unwrap_or_default();
        Self { tiles: p }
    }

    pub fn take_turn(
        &mut self,
        board: Board,
        draw_pile: &Rc<RefCell<DrawPile>>,
        play_size_upper_bound: Option<usize>,
    ) -> Board {
        let combination_upper_bound = min(play_size_upper_bound.unwrap_or(3), self.tiles.len());
        for combination_size in (1..combination_upper_bound + 1).rev() {
            for combination in self.tiles.iter().combinations(combination_size) {
                let mut tiles: Vec<Tile> = Vec::new();
                // this is awful. idk what I'm doing
                combination
                    .iter()
                    .for_each(|tile| tiles.push(tile.to_owned().to_owned()));
                match board_solver::add_to_board(&board, &tiles) {
                    Ok(solution) => {
                        self.tiles.retain(|tile| !tiles.contains(tile));
                        return solution;
                    }
                    Err(_e) => continue,
                }
            }
        }

        let new_tile = draw_pile.borrow_mut().draw().unwrap();
        self.tiles.push(new_tile);

        return board;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::board::Board;
    use crate::draw_pile::DrawPile;
    use crate::play::Play;
    use crate::tile::Color;
    use crate::tile::Tile;
    use std::cell::RefCell;
    use std::rc::Rc;

    #[test]
    fn test_take_turn() {
        {
            let mut board = Board::new();
            board.add_play(Play::new(Some(vec![
                Tile::new(Color::Red, 1).unwrap(),
                Tile::new(Color::Red, 2).unwrap(),
                Tile::new(Color::Red, 3).unwrap(),
            ])));
            let draw_pile = Rc::new(RefCell::new(DrawPile::new(Some(false))));
            let mut hand = Hand::new(Some(vec![Tile::new(Color::Red, 4).unwrap()]));
            let solution = hand.take_turn(board, &draw_pile, None);
            assert_eq!(solution.plays.len(), 1);
            assert_eq!(solution.plays[0].tiles.len(), 4);
        }

        {
            let mut board = Board::new();
            board.add_play(Play::new(Some(vec![
                Tile::new(Color::Red, 1).unwrap(),
                Tile::new(Color::Red, 2).unwrap(),
                Tile::new(Color::Red, 3).unwrap(),
            ])));
            let draw_pile = Rc::new(RefCell::new(DrawPile::new(Some(false))));
            let mut hand = Hand::new(Some(vec![
                Tile::new(Color::Yellow, 1).unwrap(),
                Tile::new(Color::Red, 1).unwrap(),
                Tile::new(Color::Black, 1).unwrap(),
            ]));
            let solution = hand.take_turn(board, &draw_pile, None);
            assert_eq!(solution.plays.len(), 2);
            assert_eq!(solution.plays[0].tiles.len(), 3);
            assert_eq!(solution.plays[1].tiles.len(), 3);
        }

        {
            let board = Board::new();
            let draw_pile = Rc::new(RefCell::new(DrawPile::new(Some(false))));
            let mut hand = Hand::new(Some(vec![
                Tile::new(Color::Yellow, 1).unwrap(),
                Tile::new(Color::Red, 1).unwrap(),
                Tile::new(Color::Black, 1).unwrap(),
            ]));
            let solution = hand.take_turn(board, &draw_pile, None);
            assert_eq!(solution.plays.len(), 1);
            assert_eq!(solution.plays[0].tiles.len(), 3);
        }
    }
}
