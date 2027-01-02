//! Criterion benchmark for the denoisers.

mod common;

use std::hint::black_box;

use bfd_core::{Channel, ChannelNoise, Denoiser, NlBayes, NoiseModel, Plane, Planes, Wavelet};
use criterion::Criterion;

const CROP_WIDTH: usize = 870;
const CROP_HEIGHT: usize = 580;

fn crop_planes(planes: &Planes, width: usize, height: usize) -> Planes {
    let planes = std::array::from_fn(|index| {
        let source = planes.get(Channel::ALL[index]);
        let mut data = Vec::with_capacity(width * height);
        for y in 0..height {
            let start = y * source.width();
            data.extend_from_slice(&source.data()[start..start + width]);
        }
        Plane::new(width, height, data).expect("valid benchmark crop")
    });
    Planes::new(planes).expect("matching benchmark crop planes")
}

fn main() {
    let planes = common::noisy_planes();
    let crop = crop_planes(&planes, CROP_WIDTH, CROP_HEIGHT);
    let model = NoiseModel::new(std::array::from_fn(|index| {
        let (gain, sigma) = common::MODELS[index];
        ChannelNoise::new(gain, sigma * sigma).expect("valid benchmark channel noise")
    }));
    let wavelet = Wavelet::default();
    let nl_bayes = NlBayes::default();
    let mut criterion = Criterion::default().sample_size(10).configure_from_args();

    let mut group = criterion.benchmark_group("denoise");
    group.bench_function("wavelet_32mp", |bencher| {
        bencher.iter(|| black_box(wavelet.denoise(black_box(&planes), black_box(&model))));
    });
    group.bench_function("nl_bayes_2mp", |bencher| {
        // 870x580 planes are 1/16 of the 32 MP planes: the 32 MP time is 16 times this.
        bencher.iter(|| black_box(nl_bayes.denoise(black_box(&crop), black_box(&model))));
    });
    group.finish();

    criterion.final_summary();
}
