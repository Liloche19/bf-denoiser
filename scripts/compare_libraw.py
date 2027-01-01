#!/usr/bin/env python3
"""Compare the raw pixels LibRaw reads from a RAW and from its bf-denoiser DNG.

Usage:
    python3 scripts/compare_libraw.py <input.RAW> <output.dng>

Both files are opened with rawpy (LibRaw). The script verifies that the DNG keeps
the whole sensor frame: the full raw_image arrays must be identical, the DNG's
raw_image_visible must equal the RAW raw_image cropped to the DNG active-area
margins, and the CFA pattern and per-channel black levels must match. It prints
the DNG white level, both visible shapes and margins, and "OK". Mismatches exit
with status 1 and a clear message on stderr.
"""

import sys

import numpy as np
import rawpy


def fail(message):
    print(f"compare_libraw: {message}", file=sys.stderr)
    sys.exit(1)


def check_equal(name, actual, expected):
    if actual.shape != expected.shape:
        fail(f"{name} shape differs: {actual.shape} != {expected.shape}")
    if not np.array_equal(actual, expected):
        differing = int(np.count_nonzero(actual != expected))
        fail(f"{name} differs in {differing} of {actual.size} values")


def main():
    if len(sys.argv) != 3:
        fail("usage: compare_libraw.py <input.RAW> <output.dng>")
    raw_path, dng_path = sys.argv[1], sys.argv[2]
    try:
        with rawpy.imread(raw_path) as raw, rawpy.imread(dng_path) as dng:
            raw_pixels = raw.raw_image
            dng_raw = dng.raw_image
            check_equal("raw_image", dng_raw, raw_pixels)

            dng_sizes = dng.sizes
            top = dng_sizes.top_margin
            left = dng_sizes.left_margin
            height = dng_sizes.height
            width = dng_sizes.width
            expected_visible = raw_pixels[top : top + height, left : left + width]
            check_equal("raw_image_visible", dng.raw_image_visible, expected_visible)

            if not np.array_equal(dng.raw_pattern, raw.raw_pattern):
                fail(f"raw_pattern differs: {dng.raw_pattern} != {raw.raw_pattern}")
            if not np.array_equal(
                dng.black_level_per_channel, raw.black_level_per_channel
            ):
                fail(
                    "black_level_per_channel differs: "
                    f"{dng.black_level_per_channel} != {raw.black_level_per_channel}"
                )

            print(f"DNG white_level: {dng.white_level}")
            print(
                "RAW visible shape: "
                f"{raw.raw_image_visible.shape}, "
                f"margins top={raw.sizes.top_margin} left={raw.sizes.left_margin}"
            )
            print(
                "DNG visible shape: "
                f"{dng.raw_image_visible.shape}, margins top={top} left={left}"
            )
            print("OK")
    except rawpy.LibRawError as error:
        fail(f"cannot read input: {error}")


if __name__ == "__main__":
    main()
