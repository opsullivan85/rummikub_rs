mod board;
mod board_solver;
mod draw_pile;
mod play;
mod tile;

fn main() {
    let p: tile::Tile = tile::Tile::new(tile::Color::Red, 13).unwrap();
    let _p2: tile::Tile = tile::Tile::new(tile::Color::Red, 12).unwrap();
    println!("{}", p);
    println!("Hello, world!");
    let mut s = play::Play::new(None);
    s.add_tile(p);
    let pile = draw_pile::DrawPile::new();
}
