//! `bfd`, the bf-denoiser command line tool.
//!
//! Commands and options come with the first denoiser (see ROADMAP.md); for now
//! the tool only answers `--help` and `--version`.

use clap::Parser;

/// A blazingly fast RAW denoiser.
#[derive(Debug, Parser)]
#[command(name = "bfd", version)]
struct Cli {}

fn main() {
    let _cli = Cli::parse();
}
