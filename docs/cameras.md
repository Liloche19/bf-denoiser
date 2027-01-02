# Camera support

bf-denoiser reads RAW files with [rawler](https://crates.io/crates/rawler). Decoding a file is only part of the job: the denoiser also needs the right black level, the level where the sensor saturates and a noise measurement. This page says for which cameras we checked all of that.

## Verified

| Camera | File | Test photos |
| --- | --- | --- |
| Canon EOS R7 | CR3 (RAW, not C-RAW) | ISO 100 to 32000, plus H (51200) |
| Canon EOS 70D | CR2 (full-size RAW) | ISO 100 to 25600 |

We have a set of test photos for each of them, and the dataset tests check that:

- the pixels and the black levels in the DNG are the ones LibRaw reads from the original file;
- the white level is the real saturation of the sensor, measured on photos with burnt-out skies;
- the camera model, CFA pattern, crop and black and white levels survive the trip to DNG (on the R7, also the lens, exposure and color tags, compared with exiftool);
- the read noise matches a series of bias frames, and the shot noise matches pairs of burst frames;
- a denoised frame is closer to the mean of its burst than the original frame is (R7 at ISO 3200 and 12800, 70D at ISO 1600 and 6400);
- binning lowers the noise by the factor the theory predicts, within 12% ([details](technical/binning.md#measured-noise)), and denoising first lowers it further (R7 at ISO 3200 and 12800, 70D at ISO 6400).

The 70D saturates at 13583 at ISO 100, 15303 from ISO 200 to 6400, and 16383 at ISO 12800 and 25600. ISO 125, 160 and the gap between 6400 and 12800 are unmeasured, so with nothing burnt out the DNG uses the metadata level, which can be a little low ([white level](technical/file-handling.md#white-level)).

## Expected to work

Other Canon cameras that write CR3 or CR2 files and that rawler decodes. They go through the same code as the two cameras above: same decoder, same masked sensor border for the black level and the read noise, same search for the saturation level in the photo. We have not tested any of them. The most likely problem is a photo with no burnt-out area: the white level then comes from the file's metadata, and highlights may look slightly off.

## Not supported yet

- Nikon, Sony and every other brand. They come one family at a time from v0.6.0 (step 10 of the [roadmap](../ROADMAP.md)). Some files may already decode, but nothing about them has been checked.
- C-RAW, Canon's lossy compressed RAW. Compression changes the noise, and we have no test files.
- Dual Pixel RAW.
- S-RAW and M-RAW, which are not Bayer mosaics any more.
- Sensors without a Bayer pattern: Fujifilm X-Trans, Foveon, monochrome.

## Help us verify your camera

Open an [issue](https://github.com/Liloche19/bf-denoiser/issues) with your camera model before you send anything, and we will agree on a way to transfer the files. Please do not attach RAW files to a pull request: they never go into the repository.

Turn off C-RAW, long-exposure and high-ISO noise reduction, and highlight tone priority. Then, at two or three ISO settings (for example 100, 3200 and 12800):

- **A burst** of 15 to 30 photos of the same still scene, on a tripod, in manual exposure and manual focus, with a remote or the self-timer. Nothing may move between the first and the last photo, including the camera.
- **A bias series** of about 20 photos with the lens cap on, at the fastest shutter speed.
- **One photo with a burnt-out area**, such as an overexposed sky, to find the saturation level.
