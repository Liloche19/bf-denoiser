//! Criterion benchmarks for mosaic split/merge and image quality metrics.

use std::hint::black_box;

use bfd_core::{CfaPattern, Mosaic, MosaicFormat, Plane, psnr, ssim};
use criterion::Criterion;

const MOSAIC_WIDTH: usize = 6982;
const MOSAIC_HEIGHT: usize = 4654;
const PLANE_WIDTH: usize = 3491;
const PLANE_HEIGHT: usize = 2327;

fn synthetic_mosaic() -> Mosaic {
    let format =
        MosaicFormat::new(CfaPattern::Rggb, [511; 4], 16_383, 14).expect("valid R7 format");
    let mut state = 0x1234_5678_u32;
    let samples = (0..MOSAIC_WIDTH * MOSAIC_HEIGHT)
        .map(|_| {
            state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            u16::try_from(state >> 18).expect("top 14 bits fit in u16")
        })
        .collect();
    Mosaic::new(MOSAIC_WIDTH, MOSAIC_HEIGHT, samples, format).expect("valid synthetic mosaic")
}

fn synthetic_plane(seed: u32) -> Plane {
    let mut state = seed;
    let mut data = Vec::with_capacity(PLANE_WIDTH * PLANE_HEIGHT);
    for _ in 0..PLANE_WIDTH * PLANE_HEIGHT {
        state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        let bits = u16::try_from(state >> 16).expect("top 16 bits fit in u16");
        data.push(f32::from(bits) / 65_536.0);
    }
    Plane::new(PLANE_WIDTH, PLANE_HEIGHT, data).expect("valid synthetic plane")
}

fn main() {
    let mosaic = synthetic_mosaic();
    let format = *mosaic.format();
    let planes = mosaic.split();
    let reference = synthetic_plane(0x9E37_79B9);
    let test = synthetic_plane(0x243F_6A88);

    let mut criterion = Criterion::default().sample_size(10).configure_from_args();

    let mut group = criterion.benchmark_group("split_merge");
    group.bench_function("split", |bencher| {
        bencher.iter(|| black_box(&mosaic).split());
    });
    group.bench_function("merge", |bencher| {
        bencher.iter(|| {
            Mosaic::merge(black_box(&planes), format).expect("split planes are valid for merge")
        });
    });
    group.finish();

    let mut group = criterion.benchmark_group("quality");
    group.bench_function("psnr", |bencher| {
        bencher.iter(|| {
            psnr(black_box(&reference), black_box(&test), 1.0).expect("planes have the same size")
        });
    });
    group.bench_function("ssim", |bencher| {
        bencher.iter(|| {
            ssim(black_box(&reference), black_box(&test), 1.0).expect("planes have the same size")
        });
    });
    group.finish();

    criterion.final_summary();
}
