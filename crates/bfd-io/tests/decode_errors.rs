//! Synthetic decoding error tests that run without a dataset.

use std::fs;
use std::path::Path;

use bfd_io::{Error, decode};

#[test]
fn missing_file_is_a_decode_error_naming_the_path() {
    let path = Path::new("/nonexistent/bf-denoiser/missing.CR3");
    let error = decode(path).expect_err("missing file should fail");
    assert!(
        matches!(error, Error::Decode { .. }),
        "expected Decode, got {error:?}"
    );
    assert!(
        error.to_string().contains("missing.CR3"),
        "message {:?} should contain the path",
        error.to_string()
    );
}

#[test]
fn text_file_is_an_error_without_panicking() {
    let file = tempfile::NamedTempFile::new().expect("create temp file");
    fs::write(file.path(), b"not a raw file").expect("write temp file");
    let path = file.path().to_path_buf();
    let error = decode(&path).expect_err("text file should fail");
    assert!(
        error
            .to_string()
            .contains(path.to_str().expect("utf-8 path")),
        "message {:?} should contain the path",
        error.to_string()
    );
}
