use criterion::{Criterion, criterion_group, criterion_main};
use day1::{p1, p2};
use std::hint::black_box;

fn day1(c: &mut Criterion) {
    let input = include_str!("../input.txt");
    c.bench_function("day1_both", |b| {
        b.iter(|| {
            let input = black_box(input);
            (p1(input), p2(input))
        });
    });
}

criterion_group!(benches, day1);
criterion_main!(benches);
