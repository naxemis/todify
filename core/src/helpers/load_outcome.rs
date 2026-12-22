// Copyright (c) 2026 naxemis
// AGPL 3.0

use std::fmt;
use std::path::PathBuf;

use crate::managers::list_manager::ListManager;

/// The result of loading the lists.
#[derive(Clone)]
pub enum LoadOutcome {
    /// `lists.json` was loaded.
    Loaded(ListManager),
    /// A backup was loaded and written back to `lists.json`.
    Recovered {
        manager: ListManager,
        /// The backup the lists were loaded from.
        source: PathBuf,
        /// The copy of the unusable `lists.json`, or `None` if there was no `lists.json`.
        kept_corrupt: Option<PathBuf>,
    },
    /// Neither `lists.json` nor a backup exists.
    Missing,
}

impl fmt::Debug for LoadOutcome {
    /// Prints the variant and, for recovery, both paths. `ListManager` has no
    /// `Debug`, so the loaded data is elided.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Loaded(_) => f.write_str("Loaded(..)"),
            Self::Recovered {
                source,
                kept_corrupt,
                ..
            } => f
                .debug_struct("Recovered")
                .field("source", source)
                .field("kept_corrupt", kept_corrupt)
                .finish_non_exhaustive(),
            Self::Missing => f.write_str("Missing"),
        }
    }
}
