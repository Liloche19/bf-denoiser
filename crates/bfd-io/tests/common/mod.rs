use std::env;
use std::fs;
use std::path::{Path, PathBuf};

#[expect(
    unreachable_pub,
    reason = "shared helper module included by the integration tests"
)]
pub fn dataset() -> Option<PathBuf> {
    env::var_os("BFD_DATASET")
        .filter(|value| !value.is_empty())
        .map(PathBuf::from)
}

#[expect(
    unreachable_pub,
    reason = "shared helper module included by the integration tests"
)]
pub fn raws(dataset: &Path, series: &str) -> Vec<PathBuf> {
    let directory = dataset.join(series);
    let mut files: Vec<PathBuf> = fs::read_dir(&directory)
        .unwrap_or_else(|error| panic!("cannot read {}: {error}", directory.display()))
        .map(|entry| entry.expect("directory entry").path())
        .filter(|path| {
            path.extension()
                .and_then(|extension| extension.to_str())
                .is_some_and(|extension| matches!(extension, "CR2" | "CR3"))
        })
        .collect();
    files.sort();
    files
}

#[expect(
    unreachable_pub,
    reason = "shared helper module included by the integration tests"
)]
pub fn first_raw(dataset: &Path, series: &str) -> PathBuf {
    raws(dataset, series)
        .into_iter()
        .next()
        .unwrap_or_else(|| panic!("no RAW file in {}", dataset.join(series).display()))
}
