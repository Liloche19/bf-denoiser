//! Criterion benchmark for single-image noise estimation.

mod common;

use std::hint::black_box;

use bfd_core::estimate_noise;
use criterion::Criterion;

fn main() {
    let planes = common::noisy_planes();
    let mut criterion = Criterion::default().sample_size(10).configure_from_args();

    let mut group = criterion.benchmark_group("noise");
    group.bench_function("estimate_noise", |bencher| {
        bencher.iter(|| {
            black_box(
                estimate_noise(black_box(&planes), None)
                    .expect("benchmark planes have enough blocks"),
            )
        });
    });
    group.finish();

    criterion.final_summary();
}
