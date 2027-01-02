# File handling

This page covers how bf-denoiser reads a camera RAW file and writes it back as a DNG without losing what an editor needs. Decoding, level detection and metadata handling live in [`crates/bfd-io/src/decode.rs`](../../crates/bfd-io/src/decode.rs), [`crates/bfd-io/src/white.rs`](../../crates/bfd-io/src/white.rs) and [`crates/bfd-io/src/dng.rs`](../../crates/bfd-io/src/dng.rs). A DNG (Digital Negative) is an open TIFF-based RAW container.

## Reading the file

bf-denoiser reads RAW files with rawler 0.8. `decode` accepts only a 2x2 Bayer mosaic of integer samples: one component per pixel, integer sample data, and a 2x2 color filter array (CFA) of red, green and blue sites. Anything else returns `Error::Unsupported`. The cameras and formats we checked are listed on [the camera page](../cameras.md).

`decode` returns a `RawImage` with three parts: the active-area `mosaic`, an optional `masked` optical-black border, and `metadata`. The metadata carries the full sensor frame as rawler decoded it, the EXIF and camera metadata, the DNG raw and root tags, the XMP packet if present, the embedded preview image if present, the mosaic origin and the bit depth. The sample values are integers in ADU (analog-to-digital units), the numbers the sensor converter outputs.

rawler reports 16 bits per sample for CR3 regardless of the sensor depth. For CR3 the bit depth is the smallest one that holds rawler's white level, which gives 14 on the R7; other formats use rawler's bits per sample.

## Active area, masked border and crop

Canon sensors surround the active area with rows and columns covered by metal. These optical black pixels receive no light and measure the sensor's black level; on these sensors they sit left of and above the active area. The active area starts after them, and the decoder reports its origin and size inside the full sensor frame.

rawler uses the IAD1 active-area offsets, whose right and bottom limits can stop up to 5 pixels short on Canon CR3 files. `extend_cr3_active_area` extends the area to the sensor's right and bottom edges, as LibRaw does, and rounds both dimensions down to even numbers because the mosaic splits into 2x2 cells. On the R7 this gives origin (144, 72) and a 6984x4660 mosaic inside a 7128x4732 sensor frame. On the 70D it gives origin (72, 38) and a 5496x3670 mosaic.

rawler also reports a recommended crop inside the mosaic. `Metadata::default_crop` clamps it to the mosaic; on the R7 it is 6960x4640 at (12, 12) relative to the mosaic origin. The DNG writer stores this as `DefaultCropOrigin` and `DefaultCropSize`. The full mosaic stays in the file, so the pixels outside the crop are kept.

## Black level

On CR2 and CR3 files, the black level comes from the masked columns left of the active area. `masked_black_levels` averages those columns per CFA channel over the active rows, skipping the two outermost columns on each side: the first two columns of the frame and the two columns next to the active area. It divides each sum by its count with integer division, so the average is truncated toward zero. This is LibRaw's rule for `black_level_per_channel`, which is why our DNG reports the same black levels as LibRaw computes from the original file.

For the R7 the level is 511 at ISO 100 and 200, and 2047 from ISO 800. One ISO 12800 bias frame (a dark exposure with the lens cap on) gives 2046, 2046, 2047 and 2048 for R, G1, G2 and B. The 70D gives about 2048 at every ISO; on one ISO 1600 photo rawler's own level was 2049, while the masked border and LibRaw both give 2048.

Files without that masked border, including DNG input, use the black level stored in the file (`black_levels`). The stored table may be 1x1 or 2x2, and rational values are rounded to the nearest integer with halves up.

`masked_mosaic` returns the same masked columns as `RawImage::masked`, with the same CFA phase and format as the mosaic: 140x4660 pixels on the R7 and 68x3670 on the 70D. The strip must be at least 32 columns wide or it is omitted. The noise estimator uses it to measure read noise, as described under [read noise from the masked border](noise-model.md#read-noise-from-the-masked-border).

## White level

Editors treat samples at the white level as burnt out. If the level is too low, highlights that still hold data are clipped; if it is too high, burnt-out areas are not recognized as white and look gray or tinted. The value Canon stores in metadata is not the sensor's saturation, as this table shows:

| Camera | ISO | Metadata level as rawler reads it | Measured saturation |
| --- | --- | --- | --- |
| R7 | every ISO | 12735 | 16383 |
| 70D | 100 | 12277 | 13583 |
| 70D | 1600 | 15092 | 15303 |

The measured saturation comes from photos with burnt-out skies:

| Camera | ISO | Saturation |
| --- | --- | --- |
| R7 | 100 | greens 16383, blue 16372 |
| R7 | 800, 6400, 32000, 51200 (H) | greens 16383, blue 16376 |
| 70D | 100 | greens 13583 |
| 70D | 200, 400, 800, 1600, 3200, 6400 | greens 15303 |
| 70D | 12800, 25600 (H) | greens 16383 |

`resolve_white_level` tries three sources in order:

1. A saturation spike in the photo's own histogram. `channel_spike` scans each channel's histogram of the active area from the highest code down to 75% of the metadata level, rounded up. It takes the first code with at least 100 pixels, at least 4 times the largest count in the 32 codes below it, and more pixels than everything above it. The count floor rejects isolated hot pixels, which can sit above saturation; requiring more pixels than all codes above rejects a sparse tail of hot pixels; the 4x ratio over the 32 codes below rejects smooth highlights and the comb-like histograms some high ISOs produce, where regular gaps leave a code far ahead of its neighbors. The lowest channel spike sets the candidate, but spikes within 0.1% of the code range above it belong to the same saturation, which is 16 codes at 14 bits, and the highest of that group wins. This is how the R7 keeps 16383 while its blue channel stops at 16372 or 16376.
2. The measured table above when no channel has a spike. The table has gaps: for the 70D between ISO 100 and 200 (ISO 125 and 160) and between ISO 6400 and 12800, and for other cameras outside the measured rows. If nothing in the photo is burnt out at a missing ISO, the level falls through to the metadata value.
3. The metadata level. For CR3 this is the top of the code range, 16383 on the R7, because rawler's 12735 is Canon's linearity limit; for CR2 it is rawler's level. The result is clamped to the maximum code of the bit depth. DNG input is not resolved here: its `WhiteLevel` tag is kept untouched so our own DNG files round trip.

## Writing the DNG

[`crates/bfd-io/src/dng.rs`](../../crates/bfd-io/src/dng.rs) writes the DNG with rawler's DNG writer. The file is tagged DNG 1.6 and declares that software supporting DNG 1.4 can read it (`DNGBackwardVersion`). Samples use lossless JPEG compression, which supports 10 to 16 bits per sample. Output keeps the mosaic's own bit depth by default. `convert --bits 16` shifts samples, black levels and white level left, a factor of 4 from 14 bits with no rounding. A mosaic below 10 bits needs `--bits 16`, because lossless JPEG cannot store it.

```text
DNG with preview
  IFD0
    thumbnail
    camera metadata, color matrices, AsShotNeutral, XMP
    SubIFD 0
      raw mosaic, full sensor frame with masked borders
      ActiveArea, DefaultCropOrigin, DefaultCropSize
      BlackLevel (2x2), WhiteLevel, CFAPattern2
    SubIFD 1
      JPEG preview

DNG without preview
  IFD0
    raw mosaic and its raw tags
    camera metadata
```

The raw image is the full sensor frame, masked borders included, with `ActiveArea`, `DefaultCropOrigin`, `DefaultCropSize`, a 2x2 `BlackLevel`, `WhiteLevel` and the CFA pattern. Without a preview (`--no-preview`, or a source that has none) the raw image goes in IFD0 itself. The preview is the camera's own JPEG re-encoded, so it is not denoised.

`write_dng_with_options` creates a temporary file in the same directory as the target, writes and flushes the DNG, and renames it into place at the end. A failure removes the temporary file and leaves no partial output file. The option values and metadata are validated before the temporary file is created.

### Linear DNG

`bfd bin` and `bfd denoise --bin` write a linear DNG from [`crates/bfd-io/src/linear.rs`](../../crates/bfd-io/src/linear.rs). The IFD layout is the same: the raw image goes in SubIFD 0 when a preview is embedded and in IFD0 otherwise. The raw image has three 16-bit samples per pixel, `PhotometricInterpretation` set to `LinearRaw` and no CFA pattern, so `decode` refuses the file as input. [Binning](binning.md) gives the scaling, crop, dropped tags and measured checks.

## What is kept and dropped

### Kept

The output keeps make, model, serial number, lens model, aperture, shutter speed, ISO, focal length, date, orientation, both color matrices and the white balance as shot (`AsShotNeutral`). The dataset test checks these with exiftool on the R7. The XMP packet is copied too when the file has one. rawler replaces the lens name with its database spelling; on CR3 `decode` puts the camera file's spelling back. The pixels also survive: LibRaw reads the same full frame from the CR3 and from our DNG, which [`scripts/compare_libraw.py`](../../scripts/compare_libraw.py) checks.

### Dropped

The embedded original file and its digests, which `dnglab` can store, are not copied. The `MaskedAreas` tag is cleared: rawler fills it from its camera database, where it can overlap the active area, and LibRaw would then compute another black level from our DNG instead of using the `BlackLevel` tag we write. Canon's MakerNotes, the block of settings private to the camera maker, do not reach the DNG of a CR3 or CR2, because rawler does not pass them on. The lens, exposure and color data above come from standard tags and do not depend on them. For DNG input, `remove_unsafe_makernotes` also drops them when the source marks them unsafe to copy (`MakerNoteSafety` = 0). Compared with `dnglab convert`, no metadata tag is missing ([PR #3](https://github.com/Liloche19/bf-denoiser/pull/3)). The white level differs: a dnglab built from its development branch writes Canon's specular white level, 13036 on the R7 at ISO 100.

White balance and lens correction are never applied. Demosaicing is not applied either, so the pixels of a mosaic DNG stay linear and mosaiced, and the camera's as-shot white balance is stored as metadata for the editor to apply as usual. The [linear DNG](binning.md) written by binning is the exception: it is already in color.
