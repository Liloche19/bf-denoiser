//! The `denoise` command: denoise each file, or bin the denoised planes.

use anyhow::Context;
use bfd_core::{BinFactor, Denoiser, Mosaic, NlBayes, Strength, Wavelet};
use bfd_io::{DngOptions, RawImage, decode, write_dng_with_options};
use clap::{Args, ValueEnum};

use crate::jobs::{InputArgs, Job};

/// Arguments of the `denoise` command.
#[derive(Debug, Args)]
pub(crate) struct DenoiseArgs {
    #[command(flatten)]
    io: InputArgs,
    /// Luminance strength: 0 is off, 100 the smoothest, lower keeps more grain [default: 35 with wavelet, 85 with nlbayes]
    #[arg(
        long,
        value_parser = parse_strength,
        allow_negative_numbers = true,
        value_name = "0..100"
    )]
    luma: Option<Strength>,
    /// Color noise strength: 0 is off, 100 the strongest [default: 50 with wavelet, 100 with nlbayes]
    #[arg(
        long,
        value_parser = parse_strength,
        allow_negative_numbers = true,
        value_name = "0..100"
    )]
    chroma: Option<Strength>,
    /// Denoising algorithm.
    #[arg(long, value_enum, default_value = "wavelet")]
    algo: Algo,
    /// Bin the denoised photo: each N-by-N block of photosites becomes one RGB pixel, written as a linear DNG [2 when given alone]
    #[arg(
        long,
        num_args = 0..=1,
        default_missing_value = "2",
        value_name = "2|4",
        value_parser = crate::parse_factor
    )]
    bin: Option<BinFactor>,
}

/// Denoising algorithms.
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
enum Algo {
    /// Fast: à trous wavelets, a few seconds per photo
    Wavelet,
    /// Slower and stronger: NL-Bayes, keeps fine textures better
    #[value(name = "nlbayes", alias = "nl-bayes")]
    NlBayes,
}

impl Algo {
    fn default_strengths(self) -> (Strength, Strength) {
        match self {
            Self::Wavelet => (Wavelet::DEFAULT_LUMA, Wavelet::DEFAULT_CHROMA),
            Self::NlBayes => (NlBayes::DEFAULT_LUMA, NlBayes::DEFAULT_CHROMA),
        }
    }

    fn denoiser(self, luma: Strength, chroma: Strength) -> Box<dyn Denoiser> {
        match self {
            Self::Wavelet => Box::new(Wavelet::new(luma, chroma)),
            Self::NlBayes => Box::new(NlBayes::new(luma, chroma)),
        }
    }
}

/// Runs the `denoise` command.
pub(crate) fn run(args: &DenoiseArgs) -> anyhow::Result<()> {
    let (default_luma, default_chroma) = args.algo.default_strengths();
    let luma = args.luma.unwrap_or(default_luma);
    let chroma = args.chroma.unwrap_or(default_chroma);
    let denoiser = if luma.percent() == 0 && chroma.percent() == 0 {
        None
    } else {
        Some(args.algo.denoiser(luma, chroma))
    };
    let bin_factor = args.bin;
    crate::jobs::run(&args.io, |job| {
        denoise_file(job, denoiser.as_deref(), bin_factor)
    })
}

fn denoise_file(
    job: &Job,
    denoiser: Option<&dyn Denoiser>,
    bin_factor: Option<BinFactor>,
) -> anyhow::Result<()> {
    let RawImage {
        mosaic,
        masked,
        metadata,
    } = decode(&job.input).with_context(|| format!("cannot decode {}", job.input.display()))?;
    let filtered = denoiser
        .map(|denoiser| {
            let planes = mosaic.split();
            let estimate = crate::estimate_raw_noise(&planes, masked.as_ref())
                .with_context(|| format!("cannot estimate the noise of {}", job.input.display()))?;
            anyhow::Ok(denoiser.denoise(&planes, estimate.model()))
        })
        .transpose()?;
    if let Some(factor) = bin_factor {
        let planes = filtered.unwrap_or_else(|| mosaic.split());
        return crate::bin::write_binned(job, &planes, factor, &metadata);
    }
    let output_mosaic = if let Some(planes) = filtered {
        Mosaic::merge(&planes, *mosaic.format()).with_context(|| {
            format!(
                "cannot merge the denoised planes of {}",
                job.input.display()
            )
        })?
    } else {
        mosaic
    };
    write_dng_with_options(
        &job.output,
        &output_mosaic,
        &metadata,
        DngOptions::default(),
    )
    .with_context(|| format!("cannot write {}", job.output.display()))
}

fn parse_strength(value: &str) -> Result<Strength, String> {
    let percent: u8 = value
        .parse()
        .map_err(|_| format!("invalid strength {value:?}: expected an integer from 0 to 100"))?;
    Strength::new(percent).map_err(|error| error.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn help_text_states_both_algorithm_defaults() {
        use clap::CommandFactory;
        let mut command = crate::Cli::command();
        let denoise = command
            .find_subcommand_mut("denoise")
            .expect("denoise subcommand");
        let help = denoise.render_help().to_string();
        for (flag, wavelet, nl_bayes) in [
            ("--luma", Wavelet::DEFAULT_LUMA, NlBayes::DEFAULT_LUMA),
            ("--chroma", Wavelet::DEFAULT_CHROMA, NlBayes::DEFAULT_CHROMA),
        ] {
            let expected = format!(
                "[default: {} with wavelet, {} with nlbayes]",
                wavelet.percent(),
                nl_bayes.percent()
            );
            assert!(
                help.contains(&expected),
                "help for {flag} should contain {expected:?}: {help}"
            );
        }
    }

    #[test]
    fn strength_parser_reports_clear_errors() {
        assert_eq!(parse_strength("0").expect("zero is valid").percent(), 0);
        assert_eq!(parse_strength("100").expect("100 is valid").percent(), 100);
        for (value, expected) in [
            ("101", "strength 101 is outside 0..=100"),
            ("-1", "invalid strength \"-1\""),
            ("abc", "invalid strength \"abc\""),
        ] {
            let error = parse_strength(value).expect_err("value should be rejected");
            assert!(
                error.contains(expected),
                "error for {value:?} was {error:?}, expected it to contain {expected:?}"
            );
        }
    }
}
