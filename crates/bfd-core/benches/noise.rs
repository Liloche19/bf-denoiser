//! Criterion benchmark for single-image noise estimation.

use std::hint::black_box;

use bfd_core::{
    CfaPattern, Channel, Mosaic, MosaicFormat, Plane, Planes, PoissonGaussian, estimate_noise,
};
use criterion::Criterion;

const MOSAIC_WIDTH: usize = 6960;
const MOSAIC_HEIGHT: usize = 4640;
const PLANE_WIDTH: usize = MOSAIC_WIDTH / 2;
const PLANE_HEIGHT: usize = MOSAIC_HEIGHT / 2;

const MODELS: [(f64, f64); 4] = [
    (0.002, 0.003),
    (0.0015, 0.002),
    (0.0015, 0.0021),
    (0.0025, 0.0035),
];

fn coordinate(value: usize) -> f32 {
    let value = u16::try_from(value).expect("benchmark coordinate fits in u16");
    f32::from(value)
}

fn noisy_planes() -> Planes {
    let width = coordinate(PLANE_WIDTH);
    let height = coordinate(PLANE_HEIGHT);
    let planes = std::array::from_fn(|_| {
        let mut data = Vec::with_capacity(PLANE_WIDTH * PLANE_HEIGHT);
        for y in 0..PLANE_HEIGHT {
            let y_fraction = coordinate(y) / height;
            for x in 0..PLANE_WIDTH {
                let x_fraction = coordinate(x) / width;
                data.push(0.005 + 0.85 * x_fraction * (0.3 + 0.7 * y_fraction));
            }
        }
        Plane::new(PLANE_WIDTH, PLANE_HEIGHT, data).expect("valid benchmark plane")
    });
    let mut planes = Planes::new(planes).expect("matching benchmark planes");
    for (index, channel) in Channel::ALL.into_iter().enumerate() {
        let (gain, sigma) = MODELS[index];
        let noise = PoissonGaussian::new(gain, sigma).expect("valid benchmark noise model");
        let seed = u64::try_from(index + 1).expect("seed fits in u64");
        noise
            .apply(planes.get_mut(channel), seed)
            .expect("benchmark signal is in the Poisson range");
    }
    let format = MosaicFormat::new(CfaPattern::Rggb, [2047; 4], 16_383, 14)
        .expect("valid 14-bit benchmark format");
    let mosaic = Mosaic::merge(&planes, format).expect("benchmark planes merge into a mosaic");
    mosaic.split()
}

fn main() {
    let planes = noisy_planes();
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
