use criterion::{black_box, criterion_group, criterion_main, Criterion};
use rand::seq::SliceRandom;
use rand::SeedableRng;
use rand_chacha::ChaCha8Rng;
use rummikub_rs::board_solver;
use rummikub_rs::draw_pile;

pub fn criterion_benchmark(c: &mut Criterion) {
    let mut pile = draw_pile::DrawPile::new(Some(false));
    let mut rng = ChaCha8Rng::seed_from_u64(42);
    pile.tiles.shuffle(&mut rng);

    c.bench_function("board_solver", |b| {
        b.iter(|| board_solver::solve(black_box(&pile.tiles)))
    });
}

criterion_group!(benches, criterion_benchmark);
criterion_main!(benches);
