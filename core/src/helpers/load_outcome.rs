// Copyright (c) 2026 naxemis
// AGPL 3.0

use std::fmt;
use std::path::PathBuf;

use crate::helpers::directory_sync::DirectorySync;
use crate::managers::list_manager::ListManager;

/// The result of loading the lists.
#[derive(Clone)]
pub enum LoadOutcome {
    /// `lists.json` was loaded.
    Loaded(ListManager),
    /// A backup was loaded and written back to `lists.json`.
    ///
    /// [`LocalStorage::load_lists_read_only`] writes nothing: the backup is not saved and
    /// no copy of `lists.json` is made.
    ///
    /// [`LocalStorage::load_lists_read_only`]: crate::helpers::local_storage::LocalStorage::load_lists_read_only
    Recovered {
        manager: ListManager,
        /// The backup the lists were loaded from.
        source: PathBuf,
        /// The copy of the unusable `lists.json`, or `None` if there was no `lists.json`.
        /// Always `None` in a read-only load.
        kept_corrupt: Option<PathBuf>,
        /// Failed if the directory sync failed after the copy or after the write back.
        /// Always done in a read-only load.
        directory_sync: DirectorySync,
    },
    /// Neither `lists.json` nor a backup exists.
    Missing,
}

impl fmt::Debug for LoadOutcome {
    /// Prints the variant and, for recovery, both paths and the result of the directory
    /// sync. `ListManager` has no `Debug`, so the loaded data is elided.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Loaded(_) => f.write_str("Loaded(..)"),
            Self::Recovered {
                source,
                kept_corrupt,
                directory_sync,
                ..
            } => f
                .debug_struct("Recovered")
                .field("source", source)
                .field("kept_corrupt", kept_corrupt)
                .field("directory_sync", directory_sync)
                .finish_non_exhaustive(),
            Self::Missing => f.write_str("Missing"),
        }
    }
}
