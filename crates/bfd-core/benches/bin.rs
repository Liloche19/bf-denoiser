//! Criterion benchmarks for binning planes into RGB pixels.

mod common;

use std::hint::black_box;

use bfd_core::{BinFactor, CfaPattern, Mosaic, MosaicFormat, bin};
use criterion::Criterion;

fn main() {
    let planes = common::noisy_planes();
    // Merging the split planes back reproduces the benchmark mosaic exactly.
    let format =
        MosaicFormat::new(CfaPattern::Rggb, [2047; 4], 16_383, 14).expect("valid benchmark format");
    let mosaic = Mosaic::merge(&planes, format).expect("benchmark planes merge back into a mosaic");
    let mut criterion = Criterion::default().sample_size(10).configure_from_args();

    let mut group = criterion.benchmark_group("bin");
    group.bench_function("2x2", |bencher| {
        bencher.iter(|| {
            black_box(bin(black_box(&planes), BinFactor::Two).expect("benchmark planes are valid"))
        });
    });
    group.bench_function("4x4", |bencher| {
        bencher.iter(|| {
            black_box(bin(black_box(&planes), BinFactor::Four).expect("benchmark planes are valid"))
        });
    });
    group.bench_function("split_and_2x2", |bencher| {
        bencher.iter(|| {
            let planes = black_box(&mosaic).split();
            black_box(bin(&planes, BinFactor::Two).expect("benchmark mosaic planes are valid"))
        });
    });
    group.finish();

    criterion.final_summary();
}
