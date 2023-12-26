mod piece;

fn main() {
    let p: piece::Piece = piece::Piece::new(piece::Color::Red, 14).unwrap();
    println!("{}", p);
    println!("Hello, world!");
}
