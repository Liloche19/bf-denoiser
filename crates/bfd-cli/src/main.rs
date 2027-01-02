//! `bfd`, the bf-denoiser command line tool.
//!
//! `denoise` denoises RAW files into DNGs, `bin` bins RAW files into linear
//! DNGs, `convert` writes a RAW file back as a DNG without denoising, and
//! `noise` prints the estimated noise model of a RAW file.

mod bin;
mod denoise;
mod jobs;

use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, bail};
use bfd_core::{
    BinFactor, Channel, Mosaic, NoiseError, NoiseEstimate, Planes, ReadNoiseSource, estimate_noise,
};
use bfd_io::{DngOptions, OutputBits, PreviewMode, decode, write_dng_with_options};
use clap::{Parser, Subcommand};

/// A blazingly fast RAW denoiser.
#[derive(Debug, Parser)]
#[command(name = "bfd", version)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Debug, Subcommand)]
enum Command {
    /// Denoise RAW files and write DNGs.
    Denoise(denoise::DenoiseArgs),
    /// Bin RAW files: each N-by-N block of photosites becomes one RGB pixel, written as a linear DNG.
    Bin(bin::BinArgs),
    /// Convert a RAW file to DNG without denoising.
    Convert {
        /// Input RAW file.
        input: PathBuf,
        /// Output DNG file.
        #[arg(short, long)]
        output: PathBuf,
        /// Write 16-bit samples instead of the file's own bit depth (lossless).
        #[arg(long, value_parser = parse_bits)]
        bits: Option<OutputBits>,
        /// Do not embed the source file's preview and thumbnail in the DNG.
        #[arg(long)]
        no_preview: bool,
    },
    /// Print the estimated noise model of a RAW file.
    Noise {
        /// Input RAW file.
        input: PathBuf,
    },
}

fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();
    match cli.command {
        Command::Denoise(args) => denoise::run(&args),
        Command::Bin(args) => bin::run(&args),
        Command::Convert {
            input,
            output,
            bits,
            no_preview,
        } => {
            let preview = if no_preview {
                PreviewMode::None
            } else {
                PreviewMode::Embedded
            };
            let options = DngOptions::new(bits.unwrap_or(OutputBits::Original)).preview(preview);
            convert(&input, &output, options)
                .with_context(|| format!("cannot convert {}", input.display()))
        }
        Command::Noise { input } => noise(&input)
            .with_context(|| format!("cannot estimate the noise of {}", input.display())),
    }
}

/// Returns whether two existing paths point at the same file, following symlinks.
fn same_file(first: &Path, second: &Path) -> anyhow::Result<bool> {
    if !first.exists() || !second.exists() {
        return Ok(false);
    }
    let first =
        fs::canonicalize(first).with_context(|| format!("cannot resolve {}", first.display()))?;
    let second =
        fs::canonicalize(second).with_context(|| format!("cannot resolve {}", second.display()))?;
    Ok(first == second)
}

fn estimate_raw_noise(
    planes: &Planes,
    masked: Option<&Mosaic>,
) -> Result<NoiseEstimate, NoiseError> {
    let dark = masked.map(Mosaic::split);
    estimate_noise(planes, dark.as_ref())
}

fn convert(input: &Path, output: &Path, options: DngOptions) -> anyhow::Result<()> {
    if same_file(input, output)? {
        bail!("output {} is the same file as input", output.display());
    }
    let image = decode(input)?;
    write_dng_with_options(output, &image.mosaic, &image.metadata, options)?;
    Ok(())
}

#[expect(
    clippy::print_stdout,
    reason = "the noise command prints its report to stdout"
)]
fn noise(input: &Path) -> anyhow::Result<()> {
    let raw = decode(input)?;
    let planes = raw.mosaic.split();
    let estimate = estimate_raw_noise(&planes, raw.masked.as_ref())?;
    let mosaic_format = raw.mosaic.format();
    let model = estimate.model().to_adu(mosaic_format);
    let input_path = input.display();
    println!(
        "Noise model of {input_path} (variance = gain x signal + read noise^2, in ADU above black)"
    );
    println!("channel  read noise (ADU)  gain (ADU/ADU)  signal used (ADU)  levels");
    for channel in Channel::ALL {
        let label = format!("{channel:?}");
        let noise = model[channel.index()];
        let range = f64::from(mosaic_format.white_level() - mosaic_format.black_level(channel));
        let (low, high) = estimate.signal_range(channel);
        let low_adu = low * range;
        let high_adu = high * range;
        let signal = format!("{low_adu:.0} - {high_adu:.0}");
        let levels = estimate.levels(channel);
        let gain = noise.gain;
        let read_noise = noise.read_noise;
        println!("{label:<7}  {read_noise:>16.2}  {gain:>14.3}  {signal:>15}  {levels:>6}");
    }
    let source = if estimate.read_noise_source() == ReadNoiseSource::DarkPixels {
        "the masked sensor border"
    } else {
        "the image (fit of the noise levels)"
    };
    println!("Read noise from: {source}");
    Ok(())
}

fn parse_bits(value: &str) -> Result<OutputBits, String> {
    match value {
        "16" => Ok(OutputBits::Sixteen),
        other => Err(format!("expected 16, got {other}")),
    }
}

fn parse_factor(value: &str) -> Result<BinFactor, String> {
    match value {
        "2" => Ok(BinFactor::Two),
        "4" => Ok(BinFactor::Four),
        other => Err(format!("expected 2 or 4, got {other}")),
    }
}
