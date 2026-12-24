use std::path::PathBuf;

use crate::errors::storage_error::StorageError;

/// Errors that can occur while moving lists between the application and a file chosen by
/// the user.
#[derive(Debug)]
pub enum TransferError {
    /// The lists could not be serialized, or a file could not be written or renamed.
    Storage(StorageError),
    /// The file to export to, at `path`, is directly in the data directory of the
    /// application.
    InsideDataDirectory { path: PathBuf },
}
