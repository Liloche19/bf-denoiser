//! Numeric casts shared by the image code.

#[expect(
    clippy::as_conversions,
    clippy::cast_precision_loss,
    reason = "pixel counts fit in f64 with enough precision for image statistics"
)]
pub(crate) fn usize_to_f64(value: usize) -> f64 {
    value as f64
}

#[expect(
    clippy::as_conversions,
    clippy::cast_possible_truncation,
    reason = "computed image samples are stored as f32"
)]
pub(crate) fn f64_to_f32(value: f64) -> f32 {
    value as f32
}
