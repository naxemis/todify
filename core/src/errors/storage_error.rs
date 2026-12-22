use std::io;
use std::path::PathBuf;

/// Errors that can occur while reading or writing local storage.
#[derive(Debug)]
pub enum StorageError {
    /// A file or directory could not be read, written, created, or renamed.
    Io { path: PathBuf, source: io::Error },
    /// Lists could not be serialized to JSON.
    Serialization { source: serde_json::Error },
    /// The file at `path` is not valid JSON or does not match the expected list format.
    Deserialization {
        path: PathBuf,
        source: serde_json::Error,
    },
    /// The platform data directory could not be determined.
    DataDirectoryNotFound,
    /// The stored file uses a format version that this build cannot read.
    UnsupportedFormatVersion { path: PathBuf, version_found: u64 },
    /// Another instance of the application holds the lock on the lock file at `path`.
    /// This is not an I/O error.
    LockedByAnotherInstance { path: PathBuf },
}
