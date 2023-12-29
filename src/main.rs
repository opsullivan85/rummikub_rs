mod board;
mod board_solver;
mod draw_pile;
mod hand;
mod play;
mod tile;

use std::{cell::RefCell, rc::Rc};
fn main() {
    let pile = Rc::new(RefCell::new(draw_pile::DrawPile::new(None)));

    let mut player1_hand = hand::Hand::new(None);
    let mut player2_hand = hand::Hand::new(None);

    for _ in 0..14 {
        player1_hand.tiles.push(pile.borrow_mut().draw().unwrap());
        player2_hand.tiles.push(pile.borrow_mut().draw().unwrap());
    }

    let mut board = board::Board::new();

    let mut player1_turn = true;
    let mut play_size: Option<usize> = None;
    for i in 0..300 {
        // play_size = if board.plays.len() == 0 || (i / 2) % 3 == 0 {
        //     println!("turn size 3");
        //     Some(3)
        // } else {
        //     println!("turn size 1");
        //     Some(1)
        // };
        if player1_turn {
            board = player1_hand.take_turn(board, &pile, play_size);
            println!("Player 1 took turn");
        } else {
            board = player2_hand.take_turn(board, &pile, play_size);
            println!("Player 2 took turn");
        }
        player1_turn = !player1_turn;
        println!("{}", board);
        println!("Player 1: {}", player1_hand);
        println!("Player 2: {}", player2_hand);
        println!("\n\n")
    }
}
