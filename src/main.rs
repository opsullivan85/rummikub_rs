mod piece;
mod set;

fn main() {
    let p: piece::Piece = piece::Piece::new(piece::Color::Red, 13).unwrap();
    let _p2: piece::Piece = piece::Piece::new(piece::Color::Red, 12).unwrap();
    println!("{}", p);
    println!("Hello, world!");
    let mut s = set::Set::new(None);
    s.add_piece(&p);
}
