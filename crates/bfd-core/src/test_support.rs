//! Synthetic scenes shared by the denoiser unit tests.

use crate::cast::{f64_to_f32, usize_to_f64};
use crate::channel::Channel;
use crate::model::{ChannelNoise, NoiseModel};
use crate::noise::PoissonGaussian;
use crate::planes::{Plane, Planes};

pub(crate) fn noisy_scene(width: usize, height: usize) -> (Planes, NoiseModel) {
    let plane = |plane_index: usize| {
        let mut data = Vec::with_capacity(width * height);
        for y in 0..height {
            for x in 0..width {
                let xf = f64_to_f32(usize_to_f64(x));
                let yf = f64_to_f32(usize_to_f64(y));
                let value = match plane_index {
                    0 => 0.18 + 0.10 * (xf / 40.0).sin() * (yf / 55.0).cos(),
                    1 | 2 => 0.30 + 0.15 * (xf / 40.0).sin() * (yf / 55.0).cos(),
                    _ => 0.15 + 0.08 * (xf / 35.0).cos(),
                };
                data.push(value);
            }
        }
        Plane::new(width, height, data).expect("valid test plane")
    };
    let planes = [plane(0), plane(1), plane(2), plane(3)];
    let mut planes = Planes::new(planes).expect("matching planes");
    let models = [
        (0.004_f64, 0.004_f64),
        (0.0045, 0.0035),
        (0.0045, 0.0035),
        (0.004, 0.004),
    ];
    for (index, channel) in Channel::ALL.into_iter().enumerate() {
        let (gain, sigma) = models[index];
        let generator = PoissonGaussian::new(gain, sigma).expect("valid noise generator");
        let seed = u64::try_from(index + 1).expect("seed fits in u64");
        generator
            .apply(planes.get_mut(channel), seed)
            .expect("signal is in Poisson range");
    }
    let channels = models
        .map(|(gain, sigma)| ChannelNoise::new(gain, sigma * sigma).expect("valid channel noise"));
    (planes, NoiseModel::new(channels))
}
