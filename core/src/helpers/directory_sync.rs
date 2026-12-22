// Copyright (c) 2026 naxemis
// AGPL 3.0

/// Whether the application directory was synced after a file in it was replaced.
///
/// A failed sync is not an error of the write: the file has already been replaced, but
/// the replacement may not survive a crash.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DirectorySync {
    /// The directory was synced. Also the result on platforms where directories are not
    /// synced, such as Windows.
    Done,
    /// The directory could not be opened or synced.
    Failed,
}

impl DirectorySync {
    /// Combines the results of two syncs: [`Self::Failed`] if either of them failed.
    pub fn combine(self, other: Self) -> Self {
        match (self, other) {
            (Self::Done, Self::Done) => Self::Done,
            (Self::Failed, _) | (_, Self::Failed) => Self::Failed,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::DirectorySync::{self, Done, Failed};

    #[test]
    fn combine_fails_when_either_sync_failed() {
        let cases: [(DirectorySync, DirectorySync, DirectorySync); 4] = [
            (Done, Done, Done),
            (Done, Failed, Failed),
            (Failed, Done, Failed),
            (Failed, Failed, Failed),
        ];

        for (first, second, expected) in cases {
            assert_eq!(first.combine(second), expected, "{first:?} {second:?}");
        }
    }
}
