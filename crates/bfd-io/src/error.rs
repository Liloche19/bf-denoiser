use std::path::PathBuf;

/// Errors returned when decoding or writing RAW files.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum Error {
    /// The file could not be read or decoded.
    #[error("cannot decode {}", path.display())]
    Decode {
        /// Path of the file that failed to decode.
        path: PathBuf,
        /// Underlying decoding error.
        #[source]
        source: Box<dyn std::error::Error + Send + Sync>,
    },
    /// The file decodes, but its image is not a 2x2 Bayer mosaic of integer samples.
    #[error("cannot decode {}: {reason}", path.display())]
    Unsupported {
        /// Path of the file.
        path: PathBuf,
        /// Why the decoded image is unsupported.
        reason: String,
    },
    /// The decoded data does not form a valid mosaic.
    #[error("cannot decode {}", path.display())]
    Mosaic {
        /// Path of the file.
        path: PathBuf,
        /// Underlying mosaic validation error.
        #[source]
        source: bfd_core::MosaicError,
    },
    /// The mosaic does not fit the metadata it is being written with.
    #[error("mosaic does not match metadata: {reason}")]
    Mismatch {
        /// Why the mosaic cannot be written with this metadata.
        reason: String,
    },
    /// The DNG could not be written.
    #[error("cannot write {}", path.display())]
    Write {
        /// Path of the target DNG file.
        path: PathBuf,
        /// Underlying I/O or DNG encoding error.
        #[source]
        source: Box<dyn std::error::Error + Send + Sync>,
    },
}
