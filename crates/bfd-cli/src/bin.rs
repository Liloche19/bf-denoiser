//! The `bin` command: bin each RAW file into a linear DNG.

use anyhow::Context;
use bfd_core::{BinFactor, Planes};
use bfd_io::{Metadata, PreviewMode, decode, write_linear_dng};
use clap::Args;

use crate::jobs::{InputArgs, Job};

/// Arguments of the `bin` command.
#[derive(Debug, Args)]
pub(crate) struct BinArgs {
    #[command(flatten)]
    io: InputArgs,
    /// Side of the square block of photosites that becomes one RGB pixel.
    #[arg(
        long,
        default_value = "2",
        value_name = "2|4",
        value_parser = crate::parse_factor
    )]
    factor: BinFactor,
}

/// Runs the `bin` command.
pub(crate) fn run(args: &BinArgs) -> anyhow::Result<()> {
    crate::jobs::run(&args.io, |job| bin_file(job, args.factor))
}

fn bin_file(job: &Job, factor: BinFactor) -> anyhow::Result<()> {
    let raw =
        decode(&job.input).with_context(|| format!("cannot decode {}", job.input.display()))?;
    write_binned(job, &raw.mosaic.split(), factor, &raw.metadata)
}

/// Bins the planes of one photo and writes them as a linear DNG.
pub(crate) fn write_binned(
    job: &Job,
    planes: &Planes,
    factor: BinFactor,
    metadata: &Metadata,
) -> anyhow::Result<()> {
    let image = bfd_core::bin(planes, factor).with_context(|| {
        format!(
            "cannot bin {} with factor {}",
            job.input.display(),
            factor.side()
        )
    })?;
    write_linear_dng(&job.output, &image, factor, metadata, PreviewMode::Embedded)
        .with_context(|| format!("cannot write {}", job.output.display()))
}
