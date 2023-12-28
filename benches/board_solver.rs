use criterion::{black_box, criterion_group, criterion_main, Criterion};
use rummikub_rs::board_solver;
use rummikub_rs::draw_pile;

pub fn criterion_benchmark(c: &mut Criterion) {
    let mut pile = draw_pile::DrawPile::new(None);
    // pile.tiles.truncate(14);

    c.bench_function("board_solver", |b| {
        b.iter(|| board_solver::solve(black_box(&pile.tiles)))
    });
}

criterion_group!(benches, criterion_benchmark);
criterion_main!(benches);
