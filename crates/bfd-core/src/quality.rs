//! Image quality metrics for normalised planes.

use crate::cast::usize_to_f64;
use crate::error::MosaicError;
use crate::planes::Plane;

/// Window side length used by [`ssim`].
const SSIM_WINDOW: usize = 8;
/// K1 weight of the luminance stabiliser in [`ssim`], from Wang et al. (2004).
const SSIM_K1: f64 = 0.01;
/// K2 weight of the contrast stabiliser in [`ssim`], from Wang et al. (2004).
const SSIM_K2: f64 = 0.03;

/// Computes the peak signal-to-noise ratio between two equally sized planes.
///
/// The mean squared error is accumulated in `f64`. Identical planes yield
/// `f64::INFINITY`.
///
/// # Errors
///
/// Returns [`MosaicError::DimensionsMismatch`] if the planes differ in size.
pub fn psnr(reference: &Plane, test: &Plane, peak: f64) -> Result<f64, MosaicError> {
    check_same_size(reference, test)?;
    let mut squared_error = 0.0_f64;
    for (&reference_value, &test_value) in reference.data().iter().zip(test.data()) {
        let difference = f64::from(reference_value) - f64::from(test_value);
        squared_error += difference * difference;
    }
    if squared_error == 0.0 {
        return Ok(f64::INFINITY);
    }
    let mse = squared_error / usize_to_f64(reference.data().len());
    Ok(10.0 * (peak * peak / mse).log10())
}

/// Computes the mean structural similarity index (SSIM) between two planes.
///
/// The local statistics use an 8x8 uniform window slid one pixel at a time
/// over all fully contained windows, as in Wang et al. (2004) without the
/// Gaussian weighting used by the original implementation. The constants are
/// `C1 = (0.01 * peak)^2` and `C2 = (0.03 * peak)^2`.
///
/// # Errors
///
/// Returns [`MosaicError::DimensionsMismatch`] if the planes differ in size,
/// or [`MosaicError::PlaneTooSmall`] if either dimension is below 8.
pub fn ssim(reference: &Plane, test: &Plane, peak: f64) -> Result<f64, MosaicError> {
    check_same_size(reference, test)?;
    let width = reference.width();
    let height = reference.height();
    if width < SSIM_WINDOW || height < SSIM_WINDOW {
        return Err(MosaicError::PlaneTooSmall {
            width,
            height,
            minimum_width: SSIM_WINDOW,
            minimum_height: SSIM_WINDOW,
        });
    }

    let c1 = (SSIM_K1 * peak).powi(2);
    let c2 = (SSIM_K2 * peak).powi(2);
    let reference_data = reference.data();
    let test_data = test.data();
    let window_area = usize_to_f64(SSIM_WINDOW * SSIM_WINDOW);

    // Per column, the sums over the current vertical window:
    // [x, x^2, y, y^2, xy]. Sliding both directions keeps the cost O(pixels).
    let mut columns = vec![[0.0_f64; 5]; width];
    for y in 0..SSIM_WINDOW {
        let reference_row = &reference_data[y * width..(y + 1) * width];
        let test_row = &test_data[y * width..(y + 1) * width];
        for ((column, &reference_value), &test_value) in
            columns.iter_mut().zip(reference_row).zip(test_row)
        {
            let x = f64::from(reference_value);
            let y_value = f64::from(test_value);
            column[0] += x;
            column[1] += x * x;
            column[2] += y_value;
            column[3] += y_value * y_value;
            column[4] += x * y_value;
        }
    }

    let mut total = 0.0_f64;
    let mut windows = 0_usize;
    let windows_per_row = width - SSIM_WINDOW + 1;
    for y in 0..=height - SSIM_WINDOW {
        if y > 0 {
            let outgoing = y - 1;
            let incoming = y + SSIM_WINDOW - 1;
            let outgoing_reference = &reference_data[outgoing * width..(outgoing + 1) * width];
            let outgoing_test = &test_data[outgoing * width..(outgoing + 1) * width];
            let incoming_reference = &reference_data[incoming * width..(incoming + 1) * width];
            let incoming_test = &test_data[incoming * width..(incoming + 1) * width];
            for (((column, &old_reference), &old_test), (&new_reference, &new_test)) in columns
                .iter_mut()
                .zip(outgoing_reference)
                .zip(outgoing_test)
                .zip(incoming_reference.iter().zip(incoming_test))
            {
                let old_x = f64::from(old_reference);
                let old_y = f64::from(old_test);
                let new_x = f64::from(new_reference);
                let new_y = f64::from(new_test);
                column[0] += new_x - old_x;
                column[1] += new_x * new_x - old_x * old_x;
                column[2] += new_y - old_y;
                column[3] += new_y * new_y - old_y * old_y;
                column[4] += new_x * new_y - old_x * old_y;
            }
        }

        let mut sums = [0.0_f64; 5];
        for column in &columns[..SSIM_WINDOW] {
            for (sum, value) in sums.iter_mut().zip(column) {
                *sum += *value;
            }
        }
        for x in 0..windows_per_row {
            if x > 0 {
                let incoming = &columns[x + SSIM_WINDOW - 1];
                let outgoing = &columns[x - 1];
                for ((sum, &new), &old) in sums.iter_mut().zip(incoming).zip(outgoing) {
                    *sum += new - old;
                }
            }
            total += window_ssim(sums, window_area, c1, c2);
            windows += 1;
        }
    }

    Ok(total / usize_to_f64(windows))
}

fn check_same_size(reference: &Plane, test: &Plane) -> Result<(), MosaicError> {
    if reference.width() != test.width() || reference.height() != test.height() {
        return Err(MosaicError::DimensionsMismatch {
            width: test.width(),
            height: test.height(),
            expected_width: reference.width(),
            expected_height: reference.height(),
        });
    }
    Ok(())
}

fn window_ssim(sums: [f64; 5], area: f64, c1: f64, c2: f64) -> f64 {
    let [sum_ref, sum_ref_sq, sum_test, sum_test_sq, sum_product] = sums;
    let mean_ref = sum_ref / area;
    let mean_test = sum_test / area;
    let variance_ref = (sum_ref_sq / area - mean_ref * mean_ref).max(0.0);
    let variance_test = (sum_test_sq / area - mean_test * mean_test).max(0.0);
    let covariance = sum_product / area - mean_ref * mean_test;
    let luminance =
        (2.0 * mean_ref * mean_test + c1) / (mean_ref * mean_ref + mean_test * mean_test + c1);
    let structure = (2.0 * covariance + c2) / (variance_ref + variance_test + c2);
    luminance * structure
}

#[cfg(test)]
mod tests {
    use super::*;

    fn plane_with(
        width: usize,
        height: usize,
        mut value: impl FnMut(usize, usize) -> f32,
    ) -> Plane {
        let mut data = Vec::with_capacity(width * height);
        for y in 0..height {
            for x in 0..width {
                data.push(value(x, y));
            }
        }
        Plane::new(width, height, data).expect("valid test plane")
    }

    fn small_f32(value: usize) -> f32 {
        f32::from(u16::try_from(value).expect("test value fits in u16"))
    }

    #[test]
    fn psnr_identical_planes_is_infinite() {
        let reference = plane_with(4, 4, |_, _| 0.5);
        let value = psnr(&reference, &reference, 1.0).expect("planes match");
        assert!(
            value.is_infinite() && value > 0.0,
            "expected +inf, got {value}"
        );
    }

    #[test]
    fn psnr_uniform_difference_is_20_db() {
        let reference = plane_with(4, 4, |_, _| 0.5);
        let test = plane_with(4, 4, |_, _| 0.6);
        let value = psnr(&reference, &test, 1.0).expect("planes match");
        assert!((value - 20.0).abs() < 1e-4, "expected 20 dB, got {value}");
    }

    #[test]
    fn psnr_alternating_difference_is_20_db() {
        let reference = plane_with(4, 4, |_, _| 0.5);
        let test = plane_with(4, 4, |x, y| if (x + y) % 2 == 0 { 0.6 } else { 0.4 });
        let value = psnr(&reference, &test, 1.0).expect("planes match");
        assert!((value - 20.0).abs() < 1e-4, "expected 20 dB, got {value}");
    }

    #[test]
    fn psnr_size_mismatch_is_error() {
        let reference = plane_with(4, 4, |_, _| 0.5);
        let test = plane_with(4, 3, |_, _| 0.5);
        let error = psnr(&reference, &test, 1.0).expect_err("sizes differ");
        assert_eq!(
            error,
            MosaicError::DimensionsMismatch {
                width: 4,
                height: 3,
                expected_width: 4,
                expected_height: 4,
            }
        );
    }

    #[test]
    fn ssim_identical_non_constant_planes_is_one() {
        let reference = plane_with(16, 16, |x, y| {
            0.1 + 0.003 * small_f32(x * 7 + y * 3) + 0.0001 * small_f32(x * y)
        });
        let value = ssim(&reference, &reference, 1.0).expect("planes match");
        assert!((value - 1.0).abs() < 1e-12, "expected 1, got {value}");
    }

    #[test]
    fn ssim_constant_planes_match_reference_value() {
        let reference = plane_with(8, 8, |_, _| 0.2);
        let test = plane_with(8, 8, |_, _| 0.4);
        let value = ssim(&reference, &test, 1.0).expect("planes match");
        // For constant planes the contrast-structure term is C2 / C2 = 1 and
        // SSIM = (2ab + C1) / (a^2 + b^2 + C1) with a = 0.2, b = 0.4,
        // C1 = 0.01^2 = 0.0001: (0.16 + 0.0001) / (0.04 + 0.16 + 0.0001).
        let expected = 0.1601 / 0.2001;
        assert!(
            (value - expected).abs() < 1e-8,
            "expected {expected}, got {value}"
        );
    }

    #[test]
    fn ssim_negated_plane_is_negative() {
        let reference = plane_with(16, 16, |x, y| if (x + y) % 2 == 0 { 0.2 } else { 0.8 });
        let test = plane_with(16, 16, |x, y| if (x + y) % 2 == 0 { 0.8 } else { 0.2 });
        let value = ssim(&reference, &test, 1.0).expect("planes match");
        assert!(value < 0.0, "expected negative SSIM, got {value}");
    }

    #[test]
    fn ssim_size_mismatch_is_error() {
        let reference = plane_with(8, 8, |_, _| 0.5);
        let test = plane_with(8, 9, |_, _| 0.5);
        let error = ssim(&reference, &test, 1.0).expect_err("sizes differ");
        assert_eq!(
            error,
            MosaicError::DimensionsMismatch {
                width: 8,
                height: 9,
                expected_width: 8,
                expected_height: 8,
            }
        );
    }

    #[test]
    fn ssim_rejects_planes_smaller_than_window() {
        for (width, height) in [(7, 8), (8, 7), (7, 7)] {
            let reference = plane_with(width, height, |_, _| 0.5);
            let error = ssim(&reference, &reference, 1.0).expect_err("plane is too small");
            assert_eq!(
                error,
                MosaicError::PlaneTooSmall {
                    width,
                    height,
                    minimum_width: 8,
                    minimum_height: 8,
                }
            );
        }
    }
}
