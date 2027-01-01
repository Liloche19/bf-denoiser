use std::path::{Path, PathBuf};

use bfd_core::{CfaPattern, Channel, Mosaic, MosaicFormat, Plane, Planes, PoissonGaussian};
use bfd_io::{Metadata, OutputBits, write_dng};

const NOISE_MODELS: [(f64, f64); 4] = [
    (0.002, 0.003),
    (0.0015, 0.002),
    (0.0015, 0.0021),
    (0.0025, 0.0035),
];

fn smooth_ramp(x: usize, y: usize, width: usize, height: usize) -> f32 {
    let x = f32::from(u16::try_from(x).expect("x fits in u16"));
    let y = f32::from(u16::try_from(y).expect("y fits in u16"));
    let width = f32::from(u16::try_from(width).expect("width fits in u16"));
    let height = f32::from(u16::try_from(height).expect("height fits in u16"));
    0.005 + 0.85 * (x / width) * (0.3 + 0.7 * y / height)
}

fn clean_planes(width: usize, height: usize) -> Planes {
    let planes = std::array::from_fn(|_| {
        let mut data = Vec::with_capacity(width * height);
        for y in 0..height {
            for x in 0..width {
                data.push(smooth_ramp(x, y, width, height));
            }
        }
        Plane::new(width, height, data).expect("valid synthetic plane")
    });
    Planes::new(planes).expect("matching synthetic planes")
}

#[expect(
    unreachable_pub,
    reason = "shared helper module included by the integration tests"
)]
pub fn synthetic_scene() -> (Planes, Mosaic, [(f64, f64); 4]) {
    let width = 512;
    let height = 384;
    let clean = clean_planes(width, height);
    let mut planes = clean.clone();
    for (index, channel) in Channel::ALL.into_iter().enumerate() {
        let (gain, sigma) = NOISE_MODELS[index];
        let noise = PoissonGaussian::new(gain, sigma).expect("valid synthetic noise model");
        let seed = u64::try_from(index + 1).expect("seed fits in u64");
        noise
            .apply(planes.get_mut(channel), seed)
            .expect("synthetic signal is in the Poisson range");
    }
    let format =
        MosaicFormat::new(CfaPattern::Rggb, [2047; 4], 16_383, 14).expect("valid synthetic format");
    let mosaic = Mosaic::merge(&planes, format).expect("synthetic planes merge into a mosaic");
    (clean, mosaic, NOISE_MODELS)
}

#[expect(
    unreachable_pub,
    reason = "shared helper module included by the integration tests"
)]
pub fn write_input(dir: &Path, mosaic: &Mosaic, name: &str) -> PathBuf {
    let path = dir.join(name);
    write_dng(
        &path,
        mosaic,
        &Metadata::synthetic(mosaic),
        OutputBits::Original,
    )
    .expect("synthetic DNG should write");
    path
}
