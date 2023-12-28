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
    for _ in 0..30 {
        if player1_turn {
            board = player1_hand.take_turn(board, &pile);
            println!("Player 1 took turn");
        } else {
            board = player2_hand.take_turn(board, &pile);
            println!("Player 2 took turn");
        }
        player1_turn = !player1_turn;
        println!("{}", board);
        println!("Player 1: {}", player1_hand);
        println!("Player 2: {}", player2_hand);
        println!("\n\n")
    }
}
