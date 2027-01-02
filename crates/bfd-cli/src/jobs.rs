//! Shared input resolution, job planning and output reporting for file commands.

use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, bail};
use clap::Args;

/// Arguments shared by commands that read RAW files and write DNG files.
#[derive(Debug, Args)]
pub(crate) struct InputArgs {
    /// RAW files, or quoted patterns such as "photos/*.CR3".
    #[arg(
        short,
        long,
        required = true,
        num_args = 1..,
        value_name = "FILE or PATTERN"
    )]
    pub(crate) input: Vec<String>,
    /// DNG file to write, or a directory for several inputs or a pattern.
    #[arg(short, long, value_name = "OUTPUT")]
    pub(crate) output: PathBuf,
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
pub(crate) struct Job {
    pub(crate) input: PathBuf,
    pub(crate) output: PathBuf,
}

/// Resolves the inputs, plans the output paths and runs `process` for each job.
///
/// A failing file does not stop the others; the error is reported on stderr
/// and the command fails at the end if any file failed.
#[expect(
    clippy::print_stdout,
    reason = "file commands report each written file on stdout"
)]
#[expect(
    clippy::print_stderr,
    reason = "file commands report failed files on stderr"
)]
pub(crate) fn run<F>(args: &InputArgs, mut process: F) -> anyhow::Result<()>
where
    F: FnMut(&Job) -> anyhow::Result<()>,
{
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
    let mut failures = 0_usize;
    for job in &jobs {
        match process(job) {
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
}
