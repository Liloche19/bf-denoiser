//! Criterion benchmarks for RAW decoding and DNG writing.

use std::env;
use std::fs;
use std::hint::black_box;
use std::path::{Path, PathBuf};

use bfd_io::{OutputBits, decode, write_dng};
use criterion::Criterion;

fn first_raw(dataset: &Path) -> PathBuf {
    let directory = dataset.join("rafales").join("iso100");
    let mut files: Vec<PathBuf> = fs::read_dir(&directory)
        .unwrap_or_else(|error| panic!("cannot read {}: {error}", directory.display()))
        .map(|entry| entry.expect("directory entry").path())
        .filter(|path| {
            path.extension()
                .and_then(|extension| extension.to_str())
                .is_some_and(|extension| extension == "CR3")
        })
        .collect();
    files.sort();
    files
        .into_iter()
        .next()
        .unwrap_or_else(|| panic!("no CR3 file in {}", directory.display()))
}

#[expect(
    clippy::print_stdout,
    reason = "the benchmark reports that it was skipped"
)]
fn main() {
    let Some(dataset) = env::var_os("BFD_DATASET")
        .filter(|value| !value.is_empty())
        .map(PathBuf::from)
    else {
        println!("skipped: BFD_DATASET is not set");
        return;
    };
    let cr3 = first_raw(&dataset);
    let raw = decode(&cr3).expect("iso100 CR3 should decode");
    let dir = tempfile::tempdir().expect("create temp dir");
    let dng = dir.path().join("bench.dng");

    let mut criterion = Criterion::default().sample_size(10).configure_from_args();
    criterion.bench_function("decode", |bencher| {
        bencher.iter(|| decode(black_box(&cr3)).expect("iso100 CR3 should decode"));
    });
    criterion.bench_function("write_dng", |bencher| {
        bencher.iter(|| {
            write_dng(
                black_box(&dng),
                black_box(&raw.mosaic),
                black_box(&raw.metadata),
                OutputBits::Original,
            )
            .expect("benchmark DNG should write");
        });
    });
    criterion.final_summary();
}
