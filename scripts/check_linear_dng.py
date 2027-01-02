#!/usr/bin/env python3
"""Compare LibRaw's binned pixels of a RAW file with a bf-denoiser linear DNG.

Usage:
    python3 scripts/check_linear_dng.py <input.RAW> <mosaic.dng> <linear.dng> <factor>

The script opens the original RAW and the linear DNG with rawpy (LibRaw). It
bins the original raw_image_visible itself with numpy: black per channel from
black_level_per_channel, white level from the mosaic DNG written by bf-denoiser,
clipping any channel block with a photosite at or above white to 65535, clamping
values below 0 to 0 and rounding with floor(x * 65535 + 0.5). It then checks
that the linear DNG's 3-component raw samples match within one step. It prints
what rawpy exposed for the linear DNG and "OK". Mismatches exit with status 1
and a clear message on stderr.
"""

import sys

import numpy as np
import rawpy


def fail(message):
    print(f"check_linear_dng: {message}", file=sys.stderr)
    sys.exit(1)


def bin_channel(normalized, positions, factor, out_h, out_w):
    cropped = normalized[: out_h * factor, : out_w * factor]
    blocks = cropped.reshape(out_h, factor, out_w, factor)
    gathered = []
    for py, px, _ in positions:
        selected = blocks[:, py::2, :, px::2]
        gathered.append(selected.transpose(0, 2, 1, 3).reshape(out_h, out_w, -1))
    samples = np.concatenate(gathered, axis=2)
    clipped = np.any(samples >= 1.0, axis=2)
    value = np.where(clipped, 1.0, samples.mean(axis=2))
    scaled = np.floor(value * 65535.0 + 0.5)
    scaled = np.where(np.isnan(scaled), 0.0, scaled)
    return np.clip(scaled, 0.0, 65535.0).astype(np.int32)


def linear_samples(linear):
    visible = linear.raw_image_visible
    raw = linear.raw_image
    if visible is not None and visible.ndim == 3 and visible.shape[2] >= 3:
        return (
            np.array(visible[:, :, :3], dtype=np.int32, copy=True),
            f"raw_image_visible {visible.shape}",
        )
    if raw is not None and raw.ndim == 3 and raw.shape[2] >= 3:
        return (
            np.array(raw[:, :, :3], dtype=np.int32, copy=True),
            f"raw_image {raw.shape}",
        )
    rgb = linear.postprocess(
        gamma=(1, 1),
        no_auto_bright=True,
        output_bps=16,
        use_camera_wb=False,
        user_wb=[1, 1, 1, 1],
        output_color=rawpy.ColorSpace.raw,
        user_flip=0,
    )
    return np.array(rgb[:, :, :3], dtype=np.int32, copy=True), f"postprocess {rgb.shape}"


def main():
    if len(sys.argv) != 5:
        fail("usage: check_linear_dng.py <input.RAW> <mosaic.dng> <linear.dng> <factor>")
    raw_path, mosaic_path, linear_path, factor_arg = sys.argv[1:5]
    try:
        factor = int(factor_arg)
    except ValueError:
        fail(f"factor is not an integer: {factor_arg}")
    if factor not in (2, 4):
        fail(f"factor must be 2 or 4, got {factor}")

    try:
        with rawpy.imread(raw_path) as raw:
            visible = np.array(raw.raw_image_visible, dtype=np.uint16, copy=True)
            pattern = np.array(raw.raw_pattern, copy=True)
            black = list(raw.black_level_per_channel)
            color_desc = raw.color_desc.decode("ascii")
            raw_sizes = raw.sizes

        with rawpy.imread(mosaic_path) as mosaic:
            mosaic_white = mosaic.white_level
            mosaic_sizes = mosaic.sizes

        white = int(mosaic_white[0]) if np.ndim(mosaic_white) else int(mosaic_white)

        with rawpy.imread(linear_path) as linear:
            actual, actual_source = linear_samples(linear)
            linear_sizes = linear.sizes

        if visible.ndim != 2:
            fail(f"original raw_image_visible is not 2-dimensional: {visible.shape}")
        height, width = visible.shape
        if (raw_sizes.height, raw_sizes.width) != (height, width):
            fail(
                "original raw_image_visible shape "
                f"{visible.shape} differs from raw.sizes {raw_sizes.height}x{raw_sizes.width}"
            )
        if (mosaic_sizes.height, mosaic_sizes.width) != (height, width):
            fail(
                "mosaic DNG visible size "
                f"{mosaic_sizes.height}x{mosaic_sizes.width} differs from RAW "
                f"{height}x{width}; binning origins differ"
            )
        out_h = height // factor
        out_w = width // factor
        if (linear_sizes.height, linear_sizes.width) != (out_h, out_w):
            fail(
                "linear DNG size "
                f"{linear_sizes.height}x{linear_sizes.width} differs from binned "
                f"{out_h}x{out_w}"
            )
        if linear_sizes.top_margin != 0 or linear_sizes.left_margin != 0:
            fail(
                "linear DNG has margins "
                f"top={linear_sizes.top_margin} left={linear_sizes.left_margin}, expected 0"
            )

        if pattern.ndim != 2 or pattern.shape[0] != 2 or pattern.shape[1] != 2:
            fail(f"expected a 2x2 Bayer raw_pattern, got shape {pattern.shape}")
        positions = {"R": [], "B": [], "G": []}
        for py in range(2):
            for px in range(2):
                index = int(pattern[py, px])
                color = color_desc[index]
                if color not in positions:
                    fail(f"unsupported channel color {color!r} in {color_desc!r}")
                positions[color].append((py, px, index))

        normalized = np.empty((height, width), dtype=np.float64)
        white_f = float(white)
        for py in range(2):
            for px in range(2):
                index = int(pattern[py, px])
                black_f = float(black[index])
                sub = visible[py::2, px::2].astype(np.float64)
                normalized[py::2, px::2] = (sub - black_f) / (white_f - black_f)

        expected = np.stack(
            [
                bin_channel(normalized, positions["R"], factor, out_h, out_w),
                bin_channel(normalized, positions["G"], factor, out_h, out_w),
                bin_channel(normalized, positions["B"], factor, out_h, out_w),
            ],
            axis=-1,
        )
        if actual.shape != expected.shape:
            fail(
                f"linear DNG raw shape {actual.shape} differs from expected "
                f"{expected.shape} (rawpy source: {actual_source})"
            )
        difference = np.abs(actual - expected)
        max_difference = int(difference.max()) if difference.size else 0
        if max_difference > 1:
            index = np.unravel_index(int(np.argmax(difference)), difference.shape)
            fail(
                f"linear DNG differs by {max_difference} at {index}: "
                f"actual {actual[index]} expected {expected[index]} "
                f"(rawpy source: {actual_source})"
            )

        print(f"RAW visible: {visible.shape}, white level {white}")
        print(f"linear DNG raw data: {actual_source}")
        print(f"max difference: {max_difference}")
        print("OK")
    except rawpy.LibRawError as error:
        fail(f"cannot read input: {error}")


if __name__ == "__main__":
    main()
