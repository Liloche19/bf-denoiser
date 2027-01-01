//! Criterion benchmark for the wavelet denoiser.

mod common;

use std::hint::black_box;

use bfd_core::{ChannelNoise, Denoiser, NoiseModel, Wavelet};
use criterion::Criterion;

fn main() {
    let planes = common::noisy_planes();
    let model = NoiseModel::new(std::array::from_fn(|index| {
        let (gain, sigma) = common::MODELS[index];
        ChannelNoise::new(gain, sigma * sigma).expect("valid benchmark channel noise")
    }));
    let wavelet = Wavelet::default();
    let mut criterion = Criterion::default().sample_size(10).configure_from_args();

    let mut group = criterion.benchmark_group("denoise");
    group.bench_function("wavelet_32mp", |bencher| {
        bencher.iter(|| black_box(wavelet.denoise(black_box(&planes), black_box(&model))));
    });
    group.finish();

    criterion.final_summary();
}
