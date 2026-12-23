// Copyright (c) 2026 naxemis
// AGPL 3.0

use std::fs::File;
use std::io::{self, Write};
use std::path::Path;

use serde::Serialize;
use todify_core::errors::storage_error::StorageError;

use crate::style::ThemeId;

const PREFERENCES_FILE_NAME: &str = "preferences.json";
const TEMP_PREFERENCES_FILE_NAME: &str = "temp_preferences.json";

/// What the user chose in Settings, kept in `preferences.json`. It is apart from
/// the lists, because a theme is a matter of the GUI only.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
pub struct Preferences {
    /// The color theme of the whole window.
    pub theme: ThemeId,
}

impl Preferences {
    /// Replaces `preferences.json` in `directory`, which must exist. The data
    /// goes to a temporary file first, so an interrupted write leaves no
    /// partly written file behind.
    ///
    /// Returns [`StorageError::Serialization`] if the data cannot be serialized,
    /// or [`StorageError::Io`] if the file cannot be written. In that case
    /// `preferences.json` keeps its previous content.
    pub fn save(&self, directory: &Path) -> Result<(), StorageError> {
        let data =
            serde_json::to_string(self).map_err(|source| StorageError::Serialization { source })?;

        let temp = directory.join(TEMP_PREFERENCES_FILE_NAME);
        let target = directory.join(PREFERENCES_FILE_NAME);

        replace_file(data.as_bytes(), &temp, &target).inspect_err(|_| {
            // The failure to report is that of the write, not of this cleanup.
            let _ = std::fs::remove_file(&temp);
        })
    }
}

/// Writes `data` to `temp`, syncs it to disk and renames it to `target`.
fn replace_file(data: &[u8], temp: &Path, target: &Path) -> Result<(), StorageError> {
    write_synced(temp, data).map_err(|source| StorageError::Io {
        path: temp.to_path_buf(),
        source,
    })?;

    std::fs::rename(temp, target).map_err(|source| StorageError::Io {
        path: target.to_path_buf(),
        source,
    })
}

/// Creates the file at `path` with `data` and waits until it is on disk. The
/// file is closed on return, so it is not open during the rename.
fn write_synced(path: &Path, data: &[u8]) -> io::Result<()> {
    let mut file = File::create(path)?;
    file.write_all(data)?;
    file.sync_all()
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn every_theme_is_saved_under_its_mockup_id() {
        let directory = TempDir::new().unwrap();

        // The second and later saves replace the file of the one before.
        for theme in ThemeId::ALL {
            let id = match theme {
                ThemeId::DarkBlue => "dark-blue",
                ThemeId::Light => "light",
                ThemeId::Graphite => "graphite",
                ThemeId::HighContrast => "high-contrast",
            };

            Preferences { theme }.save(directory.path()).unwrap();

            let path = directory.path().join(PREFERENCES_FILE_NAME);
            let saved = std::fs::read_to_string(path).unwrap();
            assert_eq!(saved, format!(r#"{{"theme":"{id}"}}"#));
        }
    }

    #[test]
    fn a_failed_save_leaves_no_temporary_file() {
        let directory = TempDir::new().unwrap();
        let target = directory.path().join(PREFERENCES_FILE_NAME);
        // A file cannot be renamed over a directory.
        std::fs::create_dir(&target).unwrap();

        let result = Preferences::default().save(directory.path());

        assert!(
            matches!(&result, Err(StorageError::Io { path, .. }) if *path == target),
            "{result:?}"
        );
        assert!(!directory.path().join(TEMP_PREFERENCES_FILE_NAME).exists());
    }
}
