mod piece;

fn main() {
    let p: piece::Piece = piece::Piece::new(piece::Color::Red, 13).unwrap();
    let p2: piece::Piece = piece::Piece::new(piece::Color::Red, 12).unwrap();
    println!("{}", p);
    println!("Hello, world!");
    assert!(p == p2);
}
