// Copyright (c) 2026 naxemis
// AGPL 3.0

use std::sync::Arc;

use crate::errors::storage_error::StorageError;

/// Whether the application directory was synced after a file in it was replaced.
///
/// A failed sync is not an error of the write: the file has already been replaced, but
/// the replacement may not survive a crash.
#[derive(Debug, Clone)]
pub enum DirectorySync {
    /// The directory was synced. Also the result on platforms where directories are not
    /// synced, such as Windows.
    Done,
    /// The directory could not be opened or synced; holds the cause. It is shared through
    /// an [`Arc`] because this result is cloned and [`StorageError`] cannot be.
    Failed(Arc<StorageError>),
}

impl DirectorySync {
    /// Combines the results of two syncs: [`Self::Failed`] if either of them failed. If
    /// both failed, the cause of the first one, `self`, is kept.
    pub fn combine(self, other: Self) -> Self {
        match self {
            Self::Done => other,
            Self::Failed(_) => self,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::DirectorySync::{Done, Failed};
    use crate::errors::storage_error::StorageError;
    use std::sync::Arc;

    /// Any error serves as a cause; these tests only tell causes apart by their `Arc`.
    fn cause() -> Arc<StorageError> {
        Arc::new(StorageError::DataDirectoryNotFound)
    }

    #[test]
    fn combine_fails_when_either_sync_failed() {
        let cases = [
            (Done, Done, false),
            (Done, Failed(cause()), true),
            (Failed(cause()), Done, true),
            (Failed(cause()), Failed(cause()), true),
        ];

        for (first, second, expected_failure) in cases {
            let combined = first.clone().combine(second.clone());

            assert_eq!(
                matches!(combined, Failed(_)),
                expected_failure,
                "{first:?} {second:?}"
            );
        }
    }

    #[test]
    fn combine_keeps_the_cause_of_the_first_sync_when_both_failed() {
        let first_cause = cause();

        let combined = Failed(Arc::clone(&first_cause)).combine(Failed(cause()));

        assert!(matches!(combined, Failed(kept) if Arc::ptr_eq(&kept, &first_cause)));
    }
}
