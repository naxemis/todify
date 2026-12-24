// Copyright (c) 2026 naxemis
// AGPL 3.0

use std::path::PathBuf;

use crate::errors::storage_error::StorageError;

/// Errors that can occur while moving lists between the application and a file chosen by
/// the user.
#[derive(Debug)]
pub enum TransferError {
    /// The lists could not be serialized, or a file could not be read, parsed, written, or
    /// renamed.
    Storage(StorageError),
    /// The file to export to, at `path`, is directly in the data directory of the
    /// application.
    InsideDataDirectory { path: PathBuf },
    /// The file to import from, at `path`, has the list format but holds no list.
    NoLists { path: PathBuf },
    /// The lists in the file at `path` contradict themselves, for example by using an ID
    /// that their ID counter would give out again.
    InconsistentLists { path: PathBuf },
    /// The import would add more lists than there are list IDs left.
    ListIdLimitReached,
}
