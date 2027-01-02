//! The `denoise` command: resolve inputs, plan outputs, then denoise each file.

use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, bail};
use bfd_core::{Denoiser, Mosaic, NlBayes, Strength, Wavelet};
use bfd_io::{DngOptions, RawImage, decode, write_dng_with_options};
use clap::{Args, ValueEnum};

/// Arguments of the `denoise` command.
#[derive(Debug, Args)]
pub(crate) struct DenoiseArgs {
    /// RAW files, or quoted patterns such as "photos/*.CR3".
    #[arg(
        short,
        long,
        required = true,
        num_args = 1..,
        value_name = "FILE or PATTERN"
    )]
    input: Vec<String>,
    /// DNG file to write, or a directory for several inputs or a pattern.
    #[arg(short, long, value_name = "OUTPUT")]
    output: PathBuf,
    /// Luminance strength: 0 is off, 100 the smoothest, lower keeps more grain [default: 35 with wavelet, 70 with nlbayes]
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

/// How an input value found its file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Origin {
    /// An existing file named directly on the command line.
    File,
    /// A file matched by a glob pattern.
    Pattern,
}

/// An input file resolved from one `-i/--input` value.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Input {
    path: PathBuf,
    origin: Origin,
}

impl Input {
    fn is_pattern(&self) -> bool {
        self.origin == Origin::Pattern
    }
}

/// Whether the output path is an existing directory.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ExistingOutput {
    Directory,
    NotDirectory,
}

/// Whether the job writes one file or a directory of files.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum OutputMode {
    File,
    Directory,
}

/// One input file and the DNG path it is written to.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Job {
    input: PathBuf,
    output: PathBuf,
}

/// Runs the `denoise` command.
#[expect(
    clippy::print_stdout,
    reason = "the denoise command reports each written file on stdout"
)]
#[expect(
    clippy::print_stderr,
    reason = "the denoise command reports failed files on stderr"
)]
pub(crate) fn run(args: &DenoiseArgs) -> anyhow::Result<()> {
    let inputs = resolve_inputs(&args.input)?;
    if inputs.is_empty() {
        bail!("no input files");
    }
    let existing = if args.output.is_dir() {
        ExistingOutput::Directory
    } else {
        ExistingOutput::NotDirectory
    };
    let mode = output_mode(existing, &inputs);
    let jobs = plan_jobs(&inputs, &args.output, mode)?;
    ensure_outputs_do_not_overwrite_inputs(&jobs, &inputs)?;
    if mode == OutputMode::Directory {
        fs::create_dir_all(&args.output)
            .with_context(|| format!("cannot create output directory {}", args.output.display()))?;
    }
    let (default_luma, default_chroma) = args.algo.default_strengths();
    let luma = args.luma.unwrap_or(default_luma);
    let chroma = args.chroma.unwrap_or(default_chroma);
    let denoiser = if luma.percent() == 0 && chroma.percent() == 0 {
        None
    } else {
        Some(args.algo.denoiser(luma, chroma))
    };
    let mut failures = 0_usize;
    for job in &jobs {
        match denoise_file(job, denoiser.as_deref()) {
            Ok(()) => println!("{} -> {}", job.input.display(), job.output.display()),
            Err(error) => {
                eprintln!("error: {}: {error:#}", job.input.display());
                failures += 1;
            }
        }
    }
    if failures > 0 {
        bail!("{failures} of {} files failed", jobs.len());
    }
    Ok(())
}

fn resolve_inputs(values: &[String]) -> anyhow::Result<Vec<Input>> {
    let mut inputs = Vec::new();
    let mut seen = HashMap::new();
    for value in values {
        let path = Path::new(value);
        if path.is_file() {
            push_input(&mut inputs, &mut seen, path.to_path_buf(), Origin::File)?;
            continue;
        }
        let entries =
            glob::glob(value).with_context(|| format!("invalid input pattern {value}"))?;
        let mut matches = Vec::new();
        for entry in entries {
            let entry = entry.with_context(|| format!("cannot read a match of {value}"))?;
            if entry.is_file() {
                matches.push(entry);
            }
        }
        if matches.is_empty() {
            bail!("input {value} matched no files");
        }
        matches.sort();
        for path in matches {
            push_input(&mut inputs, &mut seen, path, Origin::Pattern)?;
        }
    }
    Ok(inputs)
}

fn push_input(
    inputs: &mut Vec<Input>,
    seen: &mut HashMap<PathBuf, usize>,
    path: PathBuf,
    origin: Origin,
) -> anyhow::Result<()> {
    let key = fs::canonicalize(&path)
        .with_context(|| format!("cannot resolve input {}", path.display()))?;
    if let Some(&index) = seen.get(&key) {
        if origin == Origin::Pattern {
            inputs[index].origin = Origin::Pattern;
        }
    } else {
        let index = inputs.len();
        inputs.push(Input { path, origin });
        seen.insert(key, index);
    }
    Ok(())
}

fn output_mode(existing: ExistingOutput, inputs: &[Input]) -> OutputMode {
    if existing == ExistingOutput::Directory
        || inputs.len() != 1
        || inputs.iter().any(Input::is_pattern)
    {
        OutputMode::Directory
    } else {
        OutputMode::File
    }
}

fn dng_file_name(input: &Path) -> anyhow::Result<PathBuf> {
    let Some(name) = input.file_name() else {
        bail!("input {} has no file name", input.display());
    };
    let mut output = PathBuf::from(name);
    output.set_extension("dng");
    Ok(output)
}

fn plan_jobs(inputs: &[Input], output: &Path, mode: OutputMode) -> anyhow::Result<Vec<Job>> {
    let jobs = match mode {
        OutputMode::Directory => inputs
            .iter()
            .map(|input| {
                dng_file_name(&input.path).map(|name| Job {
                    input: input.path.clone(),
                    output: output.join(name),
                })
            })
            .collect::<anyhow::Result<Vec<_>>>()?,
        OutputMode::File => inputs
            .iter()
            .map(|input| Job {
                input: input.path.clone(),
                output: output.to_path_buf(),
            })
            .collect(),
    };
    for (index, first) in jobs.iter().enumerate() {
        for second in &jobs[index + 1..] {
            if first.output == second.output {
                bail!(
                    "inputs {} and {} both write to {}",
                    first.input.display(),
                    second.input.display(),
                    first.output.display()
                );
            }
        }
    }
    Ok(jobs)
}

fn ensure_outputs_do_not_overwrite_inputs(jobs: &[Job], inputs: &[Input]) -> anyhow::Result<()> {
    for job in jobs {
        for input in inputs {
            if crate::same_file(&job.output, &input.path)? {
                bail!(
                    "output {} is the same file as input {}",
                    job.output.display(),
                    input.path.display()
                );
            }
        }
    }
    Ok(())
}

fn denoise_file(job: &Job, denoiser: Option<&dyn Denoiser>) -> anyhow::Result<()> {
    let RawImage {
        mosaic,
        masked,
        metadata,
    } = decode(&job.input).with_context(|| format!("cannot decode {}", job.input.display()))?;
    let output_mosaic = if let Some(denoiser) = denoiser {
        let planes = mosaic.split();
        let estimate = crate::estimate_raw_noise(&planes, masked.as_ref())
            .with_context(|| format!("cannot estimate the noise of {}", job.input.display()))?;
        let filtered = denoiser.denoise(&planes, estimate.model());
        Mosaic::merge(&filtered, *mosaic.format()).with_context(|| {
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

    fn file(path: &str) -> Input {
        Input {
            path: PathBuf::from(path),
            origin: Origin::File,
        }
    }

    fn pattern(path: &str) -> Input {
        Input {
            path: PathBuf::from(path),
            origin: Origin::Pattern,
        }
    }

    #[test]
    fn single_plain_file_writes_to_the_output_file() {
        let inputs = [file("a.CR3")];
        assert_eq!(
            output_mode(ExistingOutput::NotDirectory, &inputs),
            OutputMode::File,
            "one plain file is a file job"
        );
        let jobs =
            plan_jobs(&inputs, Path::new("out.dng"), OutputMode::File).expect("plan succeeds");
        assert_eq!(
            jobs,
            vec![Job {
                input: PathBuf::from("a.CR3"),
                output: PathBuf::from("out.dng"),
            }]
        );
    }

    #[test]
    fn patterns_and_multiple_inputs_use_a_directory() {
        assert_eq!(
            output_mode(ExistingOutput::NotDirectory, &[pattern("*.CR3")]),
            OutputMode::Directory,
            "a pattern always writes to a directory"
        );
        assert_eq!(
            output_mode(
                ExistingOutput::NotDirectory,
                &[file("a.CR3"), file("b.CR3")]
            ),
            OutputMode::Directory,
            "several inputs write to a directory"
        );
        assert_eq!(
            output_mode(ExistingOutput::Directory, &[file("a.CR3")]),
            OutputMode::Directory,
            "an existing directory stays a directory"
        );
        assert_eq!(
            output_mode(ExistingOutput::NotDirectory, &[file("a.CR3")]),
            OutputMode::File,
            "one plain file and no existing directory write a file"
        );
    }

    #[test]
    fn directory_outputs_replace_extensions() {
        let inputs = [file("a/x.CR3"), file("a/y.raw")];
        let jobs =
            plan_jobs(&inputs, Path::new("out"), OutputMode::Directory).expect("plan succeeds");
        assert_eq!(
            jobs,
            vec![
                Job {
                    input: PathBuf::from("a/x.CR3"),
                    output: PathBuf::from("out/x.dng"),
                },
                Job {
                    input: PathBuf::from("a/y.raw"),
                    output: PathBuf::from("out/y.dng"),
                },
            ]
        );
    }

    #[test]
    fn dng_file_name_handles_missing_extensions_and_brackets() {
        assert_eq!(
            dng_file_name(Path::new("photo")).expect("has a file name"),
            PathBuf::from("photo.dng")
        );
        assert_eq!(
            dng_file_name(Path::new("[shot] 01.CR3")).expect("has a file name"),
            PathBuf::from("[shot] 01.dng")
        );
        assert_eq!(
            dng_file_name(Path::new("a.b.raw")).expect("has a file name"),
            PathBuf::from("a.b.dng")
        );
    }

    #[test]
    fn duplicate_output_names_are_rejected_naming_both_inputs() {
        for (first, second) in [("a/x.CR3", "b/x.CR3"), ("x.CR3", "x.CR2")] {
            let inputs = [file(first), file(second)];
            let error = plan_jobs(&inputs, Path::new("out"), OutputMode::Directory)
                .expect_err("outputs collide");
            let message = format!("{error:#}");
            assert!(
                message.contains(first) && message.contains(second),
                "error should name both inputs: {message}"
            );
        }
    }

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
