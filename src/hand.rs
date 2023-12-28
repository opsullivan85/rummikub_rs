use crate::board::Board;
use crate::board_solver::{self, solve};
use crate::draw_pile::{self, DrawPile};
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
        let mut s = String::new();
        s.push_str("Hand:\n");
        for tile in self.tiles.iter() {
            s.push_str(&format!("\t{}\n", tile));
        }
        write!(f, "{}", s)
    }
}

impl Hand {
    pub fn new(tiles: Option<std::vec::Vec<Tile>>) -> Self {
        let mut p: Vec<Tile> = tiles.unwrap_or_default();
        Self { tiles: p }
    }

    pub fn take_turn(&mut self, board: Board, draw_pile: &Rc<RefCell<DrawPile>>) -> Board {
        let mut took_turn = false;
        let combination_upper_bound = min(3, self.tiles.len());
        for combination_size in (1..combination_upper_bound + 1).rev() {
            for combination in self.tiles.iter().combinations(combination_size) {
                let mut tiles: Vec<Tile> = Vec::new();
                combination
                    .iter()
                    .for_each(|tile| tiles.push(tile.to_owned().to_owned()));
                match board_solver::add_to_board(&board, &tiles) {
                    Ok(solution) => {
                        return solution;
                    }
                    Err(_e) => {
                        took_turn = true;
                        break;
                    }
                }
            }
            if took_turn {
                break;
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
    use crate::tile::Color;
    use crate::tile::Tile;
    use std::cell::RefCell;
    use std::rc::Rc;

    #[test]
    fn test_take_turn() {
        let mut hand = Hand::new(Some(vec![
            Tile::new(Color::Red, 1).unwrap(),
            Tile::new(Color::Red, 2).unwrap(),
            Tile::new(Color::Red, 3).unwrap(),
        ]));
        let board = Board::new();
        let draw_pile = Rc::new(RefCell::new(DrawPile::new(Some(false))));
        draw_pile.borrow_mut().tiles = vec![Tile::new(Color::Red, 4).unwrap()];
        let solution = hand.take_turn(board, &draw_pile);
        assert_eq!(solution.plays.len(), 1);
    }
}
