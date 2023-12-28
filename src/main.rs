mod board;
mod board_solver;
mod draw_pile;
mod play;
mod tile;

fn main() {
    let pile = draw_pile::DrawPile::new(None);

    let solved = board_solver::solve(&pile.tiles);
    match solved {
        Ok(b) => println!("{}", b),
        Err(e) => println!("{}", e),
    }
}
