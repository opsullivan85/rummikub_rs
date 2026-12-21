//! Finds an example turn for the Rummikub page on owen-sullivan.com: a valid board, and two tiles from the
//! pile that can't simply be appended to any play but fit once the solver rearranges the whole board.
//! Prints the board before, the tiles played, and the board after, one play per line ("Red5 Red6 Red7").
//!
//!     cargo run --release --example website > website/turn.txt

use rand::seq::SliceRandom;
use rand::{Rng, SeedableRng};
use rand_chacha::ChaCha8Rng;
use rummikub_rs::board::Board;
use rummikub_rs::board_solver;
use rummikub_rs::draw_pile::DrawPile;
use rummikub_rs::play::Play;
use rummikub_rs::tile::{Color, Tile};

/// A random valid board of `n` plays: runs of 3 to 5 in one colour, or groups of 3 or 4 colours.
fn random_board(rng: &mut ChaCha8Rng, pile: &mut Vec<Tile>, n: usize) -> Option<Board> {
    let colors = [Color::Blue, Color::Red, Color::Yellow, Color::Black];
    let mut board = Board::new();
    for _ in 0..n {
        let want: Vec<Tile> = if rng.gen_bool(0.5) {
            let len = rng.gen_range(3..=5u8);
            let start = rng.gen_range(1..=14 - len);
            let c = colors.choose(rng).unwrap().clone();
            (start..start + len).map(|k| Tile::new(c.clone(), k).unwrap()).collect()
        } else {
            let k = rng.gen_range(1..=13u8);
            let mut cs = colors.to_vec();
            cs.shuffle(rng);
            cs.truncate(rng.gen_range(3..=4));
            cs.into_iter().map(|c| Tile::new(c, k).unwrap()).collect()
        };
        for t in &want {
            let i = pile.iter().position(|p| p == t)?;
            pile.remove(i);
        }
        board.add_play(Play::new(Some(want)));
    }
    Some(board)
}

fn line(tiles: &[Tile]) -> String {
    tiles.iter().map(|t| t.to_string()).collect::<Vec<_>>().join(" ")
}

fn print_board(label: &str, board: &Board) {
    println!("# {label}");
    for play in &board.plays {
        println!("{}", line(&play.tiles));
    }
}

fn main() {
    for seed in 0..100_000u64 {
        let mut rng = ChaCha8Rng::seed_from_u64(seed);
        let mut pile = DrawPile::new(Some(false)).tiles;
        let Some(board) = random_board(&mut rng, &mut pile, 4) else { continue };
        pile.shuffle(&mut rng);
        let hand: Vec<Tile> = pile[..2].to_vec();
        let appendable = hand.iter().any(|t| board.plays.iter().any(|p| p.can_add_tile(t)));
        if appendable {
            continue;
        }
        let Ok(after) = board_solver::add_to_board(&board, &hand) else { continue };
        eprintln!("seed {seed}");
        print_board("before", &board);
        println!("# hand\n{}", line(&hand));
        print_board("after", &after);
        return;
    }
    eprintln!("no example found");
}
