//! `bfd`, the bf-denoiser command line tool.
//!
//! Commands and options come with the first denoiser (see ROADMAP.md); for now
//! the tool only offers the provisional `convert` command, which decodes a RAW
//! file and writes it back as a DNG without denoising.

use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, bail};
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
    #[command(
        about = "Convert a RAW file to DNG without denoising (provisional, replaced by the real command in a later version)"
    )]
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
}

fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();
    match cli.command {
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
    }
}

fn convert(input: &Path, output: &Path, options: DngOptions) -> anyhow::Result<()> {
    if output.exists() && fs::canonicalize(output)? == fs::canonicalize(input)? {
        bail!("output {} is the same file as input", output.display());
    }
    let image = decode(input)?;
    write_dng_with_options(output, &image.mosaic, &image.metadata, options)?;
    Ok(())
}

fn parse_bits(value: &str) -> Result<OutputBits, String> {
    match value {
        "16" => Ok(OutputBits::Sixteen),
        other => Err(format!("expected 16, got {other}")),
    }
}
