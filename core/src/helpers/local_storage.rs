// Copyright (c) 2026 naxemis
// AGPL 3.0

use crate::errors::storage_error::StorageError;
use crate::helpers::directory_sync::DirectorySync;
use crate::helpers::load_outcome::LoadOutcome;
use crate::managers::list_manager::ListManager;
use chrono::Local;
use dirs::data_dir;
use serde::Serialize;
use std::fs::{File, TryLockError};
use std::io::Write;
use std::path::{Path, PathBuf};
#[cfg(unix)]
use std::sync::Arc;

/// On-disk layout of the lists files and of exported files: the format version followed
/// by the list data.
///
/// `lists.json`, `startup_lists.json` and the files written by
/// [`export_lists`](crate::helpers::list_transfer::export_lists) have this layout.
/// `presave_lists.json` is a byte copy of `lists.json`, so it has the same layout.
///
/// The fields of [`ListManager`] are flattened into the same JSON object.
#[derive(Serialize, Clone)]
struct ListsFile<'manager> {
    format_version: u16,
    #[serde(flatten)]
    list_manager: &'manager ListManager,
}

/// Stores the lists files in the application's data directory.
///
/// Files are stored in a `todify` subdirectory of the platform data directory:
///
/// - `lists.json` holds the current lists.
/// - `presave_lists.json` holds the previous valid `lists.json`, copied before each save.
/// - `startup_lists.json` holds a snapshot of the lists taken at application startup.
/// - `lists.corrupt-<date>.json` holds a copy of a `lists.json` that could not be parsed
///   or has an unsupported format version, made before recovery or a save overwrites it.
///   The date is the local time of the copy.
/// - `todify.lock` is an empty file. An exclusive lock on it is held as long as the
///   storage exists, so only one instance at a time can write to the directory. It is
///   never deleted: on Unix, deleting it would let two instances lock two different files
///   with the same name. The lock is not on `lists.json`, because a save replaces that
///   file by renaming another one over it.
///
/// Each write goes to a temporary file first and then replaces the target, so an
/// interrupted write does not leave a partially written file behind.
///
/// [`Self::load_lists_read_only`] reads the lists without the lock and without creating a
/// storage. It writes nothing, so a backup it loads is not written back to `lists.json`.
///
/// Lists are only serialized through this struct. When reading, the JSON is first
/// parsed as a `serde_json::Value` so that `format_version` can be checked before the
/// list data is deserialized.
#[derive(Debug)]
pub struct LocalStorage {
    app_directory: PathBuf,
    lists_path: PathBuf,
    temp_lists_path: PathBuf,
    presave_lists_path: PathBuf,
    temp_presave_lists_path: PathBuf,
    startup_lists_path: PathBuf,
    temp_startup_lists_path: PathBuf,
    temp_corrupt_lists_path: PathBuf,
    /// The locked `todify.lock`. It must stay open, because closing it releases the lock.
    _lock_file: File,
}

impl LocalStorage {
    /// Format version written to the lists files. Only this version can be loaded.
    ///
    /// Card properties did not raise it, because files without their fields load with
    /// defaults. The cost is that a build without card properties skips those fields
    /// and drops them on its next save.
    pub const FORMAT_VERSION: u16 = 1;

    /// Subdirectory of the data directory that holds all the files.
    pub(super) const APP_DIRECTORY_NAME: &str = "todify";
    const LISTS_FILE_NAME: &str = "lists.json";
    const PRESAVE_LISTS_FILE_NAME: &str = "presave_lists.json";
    const STARTUP_LISTS_FILE_NAME: &str = "startup_lists.json";

    /// Creates storage in the platform data directory.
    ///
    /// Creates the `todify` directory if it does not exist and locks `todify.lock` in it
    /// without waiting.
    ///
    /// Returns [`StorageError::DataDirectoryNotFound`] if the data directory cannot be
    /// determined, [`StorageError::LockedByAnotherInstance`] if another instance holds the
    /// lock, or [`StorageError::Io`] if the application directory cannot be created or
    /// `todify.lock` cannot be opened or locked.
    pub fn new() -> Result<Self, StorageError> {
        let data_directory = data_dir().ok_or(StorageError::DataDirectoryNotFound)?;
        Self::with_data_directory(data_directory)
    }

    /// Returns the path of `lists.json` in the platform data directory.
    ///
    /// Only builds the path: nothing is created, opened or locked. It needs no storage, so
    /// it also works while another instance holds the lock.
    ///
    /// Returns [`StorageError::DataDirectoryNotFound`] if the data directory cannot be
    /// determined.
    pub fn default_lists_path() -> Result<PathBuf, StorageError> {
        let data_directory = data_dir().ok_or(StorageError::DataDirectoryNotFound)?;
        Ok(Self::lists_path_in(&data_directory))
    }

    /// Saves `manager` to `lists.json`.
    ///
    /// An existing `lists.json` is backed up first. A valid one is copied to
    /// `presave_lists.json`. One that cannot be parsed or has an unsupported format
    /// version is copied to `lists.corrupt-<date>.json`, and `presave_lists.json` is not
    /// changed.
    ///
    /// Returns whether the application directory was synced after the write and after the
    /// `lists.corrupt-<date>.json` copy, if one was made. A failed sync is not an error;
    /// the result reports it.
    ///
    /// Returns an error if the backup or the write fails. In that case `lists.json` keeps
    /// its previous content.
    pub fn save_lists(&self, manager: &ListManager) -> Result<DirectorySync, StorageError> {
        let kept_copy = self.back_up_lists()?;
        let write_sync = self.write_lists(manager, &self.temp_lists_path, &self.lists_path)?;

        // The path of the copy is ignored here. A toast could show it later, as it does
        // after recovery from a backup.
        Ok(match kept_copy {
            Some((_, copy_sync)) => copy_sync.combine(write_sync),
            None => write_sync,
        })
    }

    /// Saves `manager` to `startup_lists.json`.
    ///
    /// `lists.json` and `presave_lists.json` are not changed.
    ///
    /// Returns whether the application directory was synced after the write. A failed
    /// sync is not an error, because `startup_lists.json` has already been replaced.
    ///
    /// Returns [`StorageError::Serialization`] if the data cannot be serialized, or
    /// [`StorageError::Io`] if the file cannot be written. In that case
    /// `startup_lists.json` keeps its previous content.
    pub fn save_startup_snapshot(
        &self,
        manager: &ListManager,
    ) -> Result<DirectorySync, StorageError> {
        self.write_lists(
            manager,
            &self.temp_startup_lists_path,
            &self.startup_lists_path,
        )
    }

    /// Loads the lists, falling back to backup copies if `lists.json` cannot be used.
    ///
    /// Candidates are tried in this order: `lists.json`, `presave_lists.json`, and
    /// `startup_lists.json`.
    ///
    /// - If `lists.json` loads, returns [`LoadOutcome::Loaded`].
    /// - If a backup loads, it is written back to `lists.json` and
    ///   [`LoadOutcome::Recovered`] is returned with the path of the backup. An existing
    ///   `lists.json` is first copied to `lists.corrupt-<date>.json`, and the path of the
    ///   copy is returned too. If the copy or the write fails, [`StorageError::Io`] is
    ///   returned and `lists.json` keeps its previous content. A failed directory sync
    ///   after the copy or the write is not an error; the outcome reports it.
    /// - If no candidate exists, returns [`LoadOutcome::Missing`].
    /// - If candidates exist but cannot be parsed, returns the first
    ///   [`StorageError::Deserialization`] error.
    ///
    /// Other errors, such as I/O errors or unsupported format versions, are returned
    /// immediately without trying the remaining candidates.
    pub fn load_lists(&self) -> Result<LoadOutcome, StorageError> {
        let Some((manager, source)) = Self::read_first_candidate(&self.app_directory)? else {
            return Ok(LoadOutcome::Missing);
        };

        if source == self.lists_path {
            return Ok(LoadOutcome::Loaded(manager));
        }

        let kept_copy = self.keep_corrupt_lists()?;
        let write_sync = self.write_lists(&manager, &self.temp_lists_path, &self.lists_path)?;

        let (kept_corrupt, directory_sync) = match kept_copy {
            Some((path, copy_sync)) => (Some(path), copy_sync.combine(write_sync)),
            None => (None, write_sync),
        };

        Ok(LoadOutcome::Recovered {
            manager,
            source,
            kept_corrupt,
            directory_sync,
        })
    }

    /// Loads the lists without the lock and without writing anything.
    ///
    /// This is for showing the lists while another instance holds the lock, and for reading
    /// them when the lock is taken over from it, because a loaded backup must not replace
    /// `lists.json` then. No storage is created, so there is nothing to save with. Neither
    /// the `todify` directory nor `todify.lock` is created or opened.
    ///
    /// The candidates and their errors are the same as in [`Self::load_lists`]. A loaded
    /// backup is returned as [`LoadOutcome::Recovered`] but is not written back to
    /// `lists.json`, so `kept_corrupt` is `None` and `directory_sync` is
    /// [`DirectorySync::Done`].
    ///
    /// Returns [`StorageError::DataDirectoryNotFound`] if the data directory cannot be
    /// determined.
    pub fn load_lists_read_only() -> Result<LoadOutcome, StorageError> {
        let data_directory = data_dir().ok_or(StorageError::DataDirectoryNotFound)?;
        Self::load_lists_read_only_from(&data_directory)
    }

    /// Does the work of [`Self::load_lists_read_only`] in the `todify` subdirectory of
    /// `data_directory`. This lets tests run against a temporary directory.
    fn load_lists_read_only_from(data_directory: &Path) -> Result<LoadOutcome, StorageError> {
        let app_directory = data_directory.join(Self::APP_DIRECTORY_NAME);

        let Some((manager, source)) = Self::read_first_candidate(&app_directory)? else {
            return Ok(LoadOutcome::Missing);
        };

        if source == app_directory.join(Self::LISTS_FILE_NAME) {
            return Ok(LoadOutcome::Loaded(manager));
        }

        Ok(LoadOutcome::Recovered {
            manager,
            source,
            kept_corrupt: None,
            // Nothing was written, so there is no sync that could fail.
            directory_sync: DirectorySync::Done,
        })
    }

    /// Reads the first usable lists file in `app_directory` and returns it with its path.
    ///
    /// Candidates are tried in this order: `lists.json`, `presave_lists.json`, and
    /// `startup_lists.json`. Nothing is written.
    ///
    /// Returns `Ok(None)` if no candidate exists, or the first
    /// [`StorageError::Deserialization`] error if candidates exist but none can be parsed.
    /// Other errors are returned immediately without trying the remaining candidates.
    fn read_first_candidate(
        app_directory: &Path,
    ) -> Result<Option<(ListManager, PathBuf)>, StorageError> {
        let mut first_error: Option<StorageError> = None;

        let candidates = [
            Self::LISTS_FILE_NAME,
            Self::PRESAVE_LISTS_FILE_NAME,
            Self::STARTUP_LISTS_FILE_NAME,
        ];

        for file_name in candidates {
            let path = app_directory.join(file_name);

            match Self::read_lists_file(&path) {
                Ok(Some(manager)) => return Ok(Some((manager, path))),
                Ok(None) => {}
                Err(error @ StorageError::Deserialization { .. }) => {
                    first_error.get_or_insert(error);
                }
                Err(other) => {
                    return Err(other);
                }
            }
        }

        match first_error {
            None => Ok(None),
            Some(first_error) => Err(first_error),
        }
    }

    /// The path of `lists.json` in the `todify` subdirectory of `data_directory`.
    fn lists_path_in(data_directory: &Path) -> PathBuf {
        data_directory
            .join(Self::APP_DIRECTORY_NAME)
            .join(Self::LISTS_FILE_NAME)
    }

    /// Creates `path` and any missing parent directories.
    ///
    /// Returns [`StorageError::Io`] with `path` if the directory cannot be created.
    fn create_directory(path: &Path) -> Result<(), StorageError> {
        match std::fs::create_dir_all(path) {
            Ok(()) => Ok(()),
            Err(source) => Err(StorageError::Io {
                path: path.to_path_buf(),
                source,
            }),
        }
    }

    /// Opens the lock file at `path`, creating it if needed, and locks it exclusively.
    /// The lock is held until the returned file is closed.
    ///
    /// Does not wait for the lock, because the caller may be on the GUI thread. The
    /// content of the file is not changed.
    ///
    /// Returns [`StorageError::LockedByAnotherInstance`] if the file is already locked, or
    /// [`StorageError::Io`] if it cannot be opened or locked, for example on a file system
    /// without lock support. Both hold `path`.
    fn lock_file(path: &Path) -> Result<File, StorageError> {
        let file = File::options()
            .write(true)
            .create(true)
            .truncate(false)
            .open(path)
            .map_err(|source| StorageError::Io {
                path: path.to_path_buf(),
                source,
            })?;

        match file.try_lock() {
            Ok(()) => Ok(file),
            Err(TryLockError::WouldBlock) => Err(StorageError::LockedByAnotherInstance {
                path: path.to_path_buf(),
            }),
            Err(TryLockError::Error(source)) => Err(StorageError::Io {
                path: path.to_path_buf(),
                source,
            }),
        }
    }

    /// Creates storage inside the `todify` subdirectory of `data_directory`.
    ///
    /// Creates the `todify` directory if it does not exist and locks `todify.lock` in it.
    /// This is used by [`Self::new`] and lets tests run against a temporary directory. It is
    /// public for the tests of other crates.
    ///
    /// Returns [`StorageError::LockedByAnotherInstance`] if another storage holds the lock,
    /// or [`StorageError::Io`] if the directory cannot be created or `todify.lock` cannot
    /// be opened or locked.
    pub fn with_data_directory(data_directory: PathBuf) -> Result<Self, StorageError> {
        let app_directory = data_directory.join(Self::APP_DIRECTORY_NAME);
        let lists_path = Self::lists_path_in(&data_directory);
        let temp_lists_path = app_directory.join("temp_lists.json");
        let presave_lists_path = app_directory.join(Self::PRESAVE_LISTS_FILE_NAME);
        let temp_presave_lists_path = app_directory.join("temp_presave_lists.json");
        let startup_lists_path = app_directory.join(Self::STARTUP_LISTS_FILE_NAME);
        let temp_startup_lists_path = app_directory.join("temp_startup_lists.json");
        let temp_corrupt_lists_path = app_directory.join("temp_corrupt_lists.json");

        Self::create_directory(&app_directory)?;
        let lock_file = Self::lock_file(&app_directory.join("todify.lock"))?;

        Ok(Self {
            app_directory,
            lists_path,
            temp_lists_path,
            presave_lists_path,
            temp_presave_lists_path,
            startup_lists_path,
            temp_startup_lists_path,
            temp_corrupt_lists_path,
            _lock_file: lock_file,
        })
    }

    /// Syncs the application directory so that renamed files survive a crash.
    ///
    /// Returns [`DirectorySync::Failed`] with [`StorageError::Io`] if the directory cannot
    /// be opened or synced.
    #[cfg(unix)]
    fn sync_app_directory(path: &Path) -> DirectorySync {
        match File::open(path).and_then(|directory| directory.sync_all()) {
            Ok(()) => DirectorySync::Done,
            Err(source) => DirectorySync::Failed(Arc::new(StorageError::Io {
                path: path.to_path_buf(),
                source,
            })),
        }
    }

    /// Does nothing on platforms where directories cannot be synced, and returns
    /// [`DirectorySync::Done`].
    #[cfg(not(unix))]
    fn sync_app_directory(_path: &Path) -> DirectorySync {
        DirectorySync::Done
    }

    /// Writes `data` to `temp`, syncs it to disk, and renames it to `target`.
    ///
    /// `target` is replaced only after the data has been synced. If any step fails,
    /// `temp` is removed and `target` keeps its previous content.
    ///
    /// Returns [`StorageError::Io`] with the path of the failed step.
    pub(super) fn replace_atomically(
        data: &[u8],
        temp: &Path,
        target: &Path,
    ) -> Result<(), StorageError> {
        let result = (|| -> Result<(), StorageError> {
            {
                let mut temp_lists = File::create(temp).map_err(|source| StorageError::Io {
                    path: temp.to_path_buf(),
                    source,
                })?;
                temp_lists
                    .write_all(data)
                    .map_err(|source| StorageError::Io {
                        path: temp.to_path_buf(),
                        source,
                    })?;
                temp_lists.sync_all().map_err(|source| StorageError::Io {
                    path: temp.to_path_buf(),
                    source,
                })?;
            }

            std::fs::rename(temp, target).map_err(|source| StorageError::Io {
                path: target.to_path_buf(),
                source,
            })?;

            Ok(())
        })();

        match result {
            Ok(()) => Ok(()),
            Err(error) => {
                let _ = std::fs::remove_file(temp);
                Err(error)
            }
        }
    }

    /// Serializes `manager` as JSON in the [`ListsFile`] layout, with the current format
    /// version.
    ///
    /// Returns [`StorageError::Serialization`] if the data cannot be serialized.
    pub(super) fn serialize_lists(manager: &ListManager) -> Result<String, StorageError> {
        let lists_file = ListsFile {
            format_version: Self::FORMAT_VERSION,
            list_manager: manager,
        };

        serde_json::to_string(&lists_file).map_err(|source| StorageError::Serialization { source })
    }

    /// Serializes `manager` with the current format version and replaces `target` with it.
    ///
    /// The data is written to `temp` first and then renamed to `target`, after which the
    /// application directory is synced. If writing fails, `target` keeps its previous
    /// content.
    ///
    /// Returns the result of the directory sync. A failed sync is not an error.
    ///
    /// Returns [`StorageError::Serialization`] if the data cannot be serialized, or
    /// [`StorageError::Io`] if the file cannot be written.
    fn write_lists(
        &self,
        manager: &ListManager,
        temp: &Path,
        target: &Path,
    ) -> Result<DirectorySync, StorageError> {
        let data = Self::serialize_lists(manager)?;

        Self::replace_atomically(data.as_bytes(), temp, target)?;

        Ok(Self::sync_app_directory(&self.app_directory))
    }

    /// Backs up the current `lists.json` before a save overwrites it.
    ///
    /// A valid file is copied to `presave_lists.json` and `None` is returned. A file that
    /// cannot be parsed or has an unsupported format version is copied by
    /// [`Self::keep_corrupt_lists`] instead, which keeps the last good presave file
    /// intact, and the result of that method is returned. Nothing is copied and `None` is
    /// returned if `lists.json` is missing.
    ///
    /// Returns [`StorageError::Io`] if the file cannot be read or copied.
    fn back_up_lists(&self) -> Result<Option<(PathBuf, DirectorySync)>, StorageError> {
        match Self::read_lists_bytes(&self.lists_path) {
            Ok(None) => Ok(None),
            Ok(Some(data)) => match Self::parse_lists_bytes(&self.lists_path, &data) {
                Ok(_) => {
                    Self::replace_atomically(
                        &data,
                        &self.temp_presave_lists_path,
                        &self.presave_lists_path,
                    )?;
                    Ok(None)
                }
                Err(
                    StorageError::Deserialization { .. }
                    | StorageError::UnsupportedFormatVersion { .. },
                ) => self.keep_corrupt_lists(),
                Err(error) => Err(error),
            },
            Err(error) => Err(error),
        }
    }

    /// Copies the current `lists.json` to `lists.corrupt-<date>.json` and returns the path
    /// of the copy with the result of the directory sync after it.
    ///
    /// This keeps a `lists.json` that cannot be used before recovery or a save overwrites
    /// it, whether it cannot be parsed or has an unsupported format version.
    ///
    /// The bytes are copied as they are, without parsing them. The date is the local time
    /// in the `%Y-%m-%dT%H-%M-%S` format, which has no colons because Windows does not
    /// allow them in file names. Nothing is copied and `None` is returned if `lists.json`
    /// is missing.
    ///
    /// Returns [`StorageError::Io`] if the file cannot be read or copied.
    fn keep_corrupt_lists(&self) -> Result<Option<(PathBuf, DirectorySync)>, StorageError> {
        let Some(data) = Self::read_lists_bytes(&self.lists_path)? else {
            return Ok(None);
        };

        let date = Local::now().format("%Y-%m-%dT%H-%M-%S");
        let corrupt_lists_path = self
            .app_directory
            .join(format!("lists.corrupt-{date}.json"));

        Self::replace_atomically(&data, &self.temp_corrupt_lists_path, &corrupt_lists_path)?;

        let directory_sync = Self::sync_app_directory(&self.app_directory);

        Ok(Some((corrupt_lists_path, directory_sync)))
    }

    /// Parses lists data and checks its format version.
    ///
    /// Data without a `format_version` field is treated as version 1.
    ///
    /// Returns [`StorageError::Deserialization`] if the data is not valid JSON or does not
    /// match the list format, or [`StorageError::UnsupportedFormatVersion`] if the version
    /// differs from [`Self::FORMAT_VERSION`]. `path` is used only for the error.
    pub(super) fn parse_lists_bytes(path: &Path, data: &[u8]) -> Result<ListManager, StorageError> {
        let mut document: serde_json::Value =
            serde_json::from_slice(data).map_err(|source| StorageError::Deserialization {
                path: path.to_path_buf(),
                source,
            })?;

        let format_version = document
            .as_object_mut()
            .and_then(|map| map.remove("format_version"));
        let format_version = match format_version {
            None => 1,
            Some(value) => serde_json::from_value::<u64>(value).map_err(|source| {
                StorageError::Deserialization {
                    path: path.to_path_buf(),
                    source,
                }
            })?,
        };

        if format_version != u64::from(Self::FORMAT_VERSION) {
            return Err(StorageError::UnsupportedFormatVersion {
                path: path.to_path_buf(),
                version_found: format_version,
            });
        };

        let manager = serde_json::from_value::<ListManager>(document).map_err(|source| {
            StorageError::Deserialization {
                path: path.to_path_buf(),
                source,
            }
        })?;

        Ok(manager)
    }

    /// Reads the raw contents of the file at `path`.
    ///
    /// Returns `Ok(None)` if the file does not exist.
    ///
    /// Returns [`StorageError::Io`] for any other read error.
    fn read_lists_bytes(path: &Path) -> Result<Option<Vec<u8>>, StorageError> {
        match std::fs::read(path) {
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Ok(data) => Ok(Some(data)),
            Err(source) => Err(StorageError::Io {
                path: path.to_path_buf(),
                source,
            }),
        }
    }

    /// Reads and parses the lists file at `path`.
    ///
    /// Returns `Ok(None)` if the file does not exist. Parsing errors are the same as
    /// [`Self::parse_lists_bytes`].
    fn read_lists_file(path: &Path) -> Result<Option<ListManager>, StorageError> {
        match Self::read_lists_bytes(path) {
            Ok(None) => Ok(None),
            Ok(Some(data)) => {
                let manager = Self::parse_lists_bytes(path, &data)?;
                Ok(Some(manager))
            }
            Err(error) => Err(error),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::errors::property_error::PropertyError;
    use crate::models::card_sort::{CardSort, SortDirection};
    use crate::models::property::{OptionDraft, PropertyKind};
    use crate::models::property_value::{Priority, PropertyValue};
    use std::collections::BTreeMap;
    use std::ffi::OsString;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::mpsc::{self, Sender};
    use std::thread;
    use std::time::{Duration, Instant};
    use tempfile::TempDir;

    fn storage(temp: &TempDir) -> LocalStorage {
        LocalStorage::with_data_directory(temp.path().to_path_buf()).unwrap()
    }

    fn write_file(path: &Path, contents: &str) {
        std::fs::write(path, contents).unwrap();
    }

    fn write_manager(path: &Path, manager: &ListManager) {
        write_file(path, &serde_json::to_string(manager).unwrap());
    }

    fn read_file(path: &Path) -> String {
        std::fs::read_to_string(path).unwrap()
    }

    fn read_manager(path: &Path) -> ListManager {
        LocalStorage::read_lists_file(path)
            .unwrap()
            .expect("File should contain a manager")
    }

    fn manager_with_lists(names: &[&str]) -> ListManager {
        let mut manager = ListManager::new();

        for name in names {
            manager.add(name).unwrap();
        }

        manager
    }

    fn corrupt_copies(storage: &LocalStorage) -> Vec<PathBuf> {
        std::fs::read_dir(&storage.app_directory)
            .unwrap()
            .map(|entry| entry.unwrap().path())
            .filter(|path| {
                let name = path.file_name().unwrap().to_string_lossy();
                name.starts_with("lists.corrupt-") && name.ends_with(".json")
            })
            .collect()
    }

    fn loaded_manager(outcome: LoadOutcome) -> ListManager {
        match outcome {
            LoadOutcome::Loaded(manager) => manager,
            other => panic!("Expected Loaded, got {other:?}"),
        }
    }

    fn recovered_manager(outcome: LoadOutcome) -> (ListManager, PathBuf, Option<PathBuf>) {
        match outcome {
            LoadOutcome::Recovered {
                manager,
                source,
                kept_corrupt,
                ..
            } => (manager, source, kept_corrupt),
            other => panic!("Expected Recovered, got {other:?}"),
        }
    }

    /// Creates the `todify` directory without a storage, so nothing is locked.
    fn create_app_directory(temp: &TempDir) -> PathBuf {
        let app_directory = temp.path().join("todify");
        std::fs::create_dir(&app_directory).unwrap();
        app_directory
    }

    /// The name and content of every file in `directory`.
    fn directory_contents(directory: &Path) -> BTreeMap<OsString, Vec<u8>> {
        std::fs::read_dir(directory)
            .unwrap()
            .map(|entry| {
                let entry = entry.unwrap();
                (entry.file_name(), std::fs::read(entry.path()).unwrap())
            })
            .collect()
    }

    #[cfg(unix)]
    #[test]
    fn sync_app_directory_is_done_for_an_existing_directory() {
        let temp = TempDir::new().unwrap();

        let directory_sync = LocalStorage::sync_app_directory(temp.path());

        assert!(
            matches!(directory_sync, DirectorySync::Done),
            "{directory_sync:?}"
        );
    }

    #[cfg(unix)]
    #[test]
    fn sync_app_directory_fails_for_a_missing_directory() {
        let temp = TempDir::new().unwrap();
        let missing = temp.path().join("missing");

        match LocalStorage::sync_app_directory(&missing) {
            DirectorySync::Failed(cause) => match cause.as_ref() {
                StorageError::Io { path, .. } => assert_eq!(path, &missing),
                other => panic!("Expected Io error, got {other:?}"),
            },
            DirectorySync::Done => panic!("Expected Failed, got Done"),
        }
    }

    #[test]
    fn lists_path_matches_the_storage_and_building_it_creates_nothing() {
        let temp = TempDir::new().unwrap();

        let lists_path = LocalStorage::lists_path_in(temp.path());

        assert_eq!(std::fs::read_dir(temp.path()).unwrap().count(), 0);
        assert_eq!(lists_path, storage(&temp).lists_path);
    }

    #[test]
    fn a_second_storage_in_the_same_directory_is_locked_out() {
        let temp = TempDir::new().unwrap();
        let _first = storage(&temp);

        match LocalStorage::with_data_directory(temp.path().to_path_buf()) {
            Err(StorageError::LockedByAnotherInstance { path }) => {
                assert_eq!(path, temp.path().join("todify").join("todify.lock"));
            }
            Err(other) => panic!("Expected LockedByAnotherInstance error, got {other:?}"),
            Ok(_) => panic!("Expected LockedByAnotherInstance error, got a storage"),
        }
    }

    #[test]
    fn dropping_the_storage_releases_the_lock() {
        let temp = TempDir::new().unwrap();
        let first = storage(&temp);

        drop(first);

        let second = LocalStorage::with_data_directory(temp.path().to_path_buf());
        assert!(second.is_ok());
    }

    #[test]
    fn a_leftover_unlocked_lock_file_does_not_block_opening() {
        let temp = TempDir::new().unwrap();
        let app_directory = temp.path().join("todify");
        std::fs::create_dir(&app_directory).unwrap();
        write_file(&app_directory.join("todify.lock"), "");

        let storage = LocalStorage::with_data_directory(temp.path().to_path_buf());
        assert!(storage.is_ok());
    }

    #[test]
    fn saving_does_not_release_the_lock() {
        let temp = TempDir::new().unwrap();
        let first = storage(&temp);

        first.save_lists(&manager_with_lists(&["A"])).unwrap();

        assert!(matches!(
            LocalStorage::with_data_directory(temp.path().to_path_buf()),
            Err(StorageError::LockedByAnotherInstance { .. })
        ));
    }

    #[test]
    fn opening_returns_io_error_when_the_lock_file_cannot_be_opened() {
        let temp = TempDir::new().unwrap();
        let lock_path = temp.path().join("todify").join("todify.lock");
        // A directory cannot be opened for writing.
        std::fs::create_dir_all(&lock_path).unwrap();

        match LocalStorage::with_data_directory(temp.path().to_path_buf()) {
            Err(StorageError::Io { path, .. }) => assert_eq!(path, lock_path),
            Err(other) => panic!("Expected Io error, got {other:?}"),
            Ok(_) => panic!("Expected Io error, got a storage"),
        }
    }

    #[test]
    fn load_lists_returns_missing_when_no_candidate_files_exist() {
        let temp = TempDir::new().unwrap();
        let storage = storage(&temp);

        let outcome = storage.load_lists().unwrap();

        assert!(matches!(outcome, LoadOutcome::Missing));
    }

    #[test]
    fn load_lists_returns_loaded_from_lists_json() {
        let temp = TempDir::new().unwrap();
        let storage = storage(&temp);
        write_manager(&storage.lists_path, &manager_with_lists(&["A"]));

        let manager = loaded_manager(storage.load_lists().unwrap());

        let list = manager.get_by_id(0).expect("List should be loaded");
        assert_eq!(list.get_name(), "A");
    }

    #[test]
    fn load_lists_preserves_next_id() {
        let temp = TempDir::new().unwrap();
        let storage = storage(&temp);

        let mut saved = manager_with_lists(&["A", "B"]);
        saved.remove(0);
        write_manager(&storage.lists_path, &saved);

        let mut manager = loaded_manager(storage.load_lists().unwrap());

        assert_eq!(manager.add("C"), Ok(2));
        assert_eq!(manager.get_by_id(2).unwrap().get_name(), "C");
    }

    #[test]
    fn load_lists_recovers_from_presave_when_lists_json_is_missing() {
        let temp = TempDir::new().unwrap();
        let storage = storage(&temp);
        write_manager(
            &storage.presave_lists_path,
            &manager_with_lists(&["Presaved"]),
        );

        let (manager, source, _) = recovered_manager(storage.load_lists().unwrap());

        assert_eq!(source, storage.presave_lists_path);
        assert_eq!(manager.get_by_id(0).unwrap().get_name(), "Presaved");
    }

    #[test]
    fn load_lists_recovers_from_presave_when_lists_json_is_corrupt() {
        let temp = TempDir::new().unwrap();
        let storage = storage(&temp);
        write_file(&storage.lists_path, "Invalid JSON");
        write_manager(
            &storage.presave_lists_path,
            &manager_with_lists(&["Presaved"]),
        );

        let (manager, source, _) = recovered_manager(storage.load_lists().unwrap());

        assert_eq!(source, storage.presave_lists_path);
        assert_eq!(manager.get_by_id(0).unwrap().get_name(), "Presaved");
    }

    #[test]
    fn load_lists_recovers_from_startup_when_earlier_candidates_are_unusable() {
        let temp = TempDir::new().unwrap();
        let storage = storage(&temp);
        write_file(&storage.lists_path, "Invalid JSON");
        write_file(&storage.presave_lists_path, "Invalid JSON");
        storage
            .save_startup_snapshot(&manager_with_lists(&["From startup"]))
            .unwrap();

        let (manager, source, _) = recovered_manager(storage.load_lists().unwrap());

        assert_eq!(source, storage.startup_lists_path);
        assert_eq!(manager.get_by_id(0).unwrap().get_name(), "From startup");
    }

    #[test]
    fn load_lists_returns_first_deserialization_error_when_all_candidates_are_corrupt() {
        let temp = TempDir::new().unwrap();
        let storage = storage(&temp);
        let corrupt_lists = "Invalid JSON";
        write_file(&storage.lists_path, corrupt_lists);
        write_file(&storage.presave_lists_path, "[]");
        write_file(&storage.startup_lists_path, "{}");

        let expected = serde_json::from_str::<ListManager>(corrupt_lists)
            .err()
            .expect("Corrupt input should fail to deserialize")
            .to_string();

        match storage.load_lists() {
            Err(StorageError::Deserialization { path, source }) => {
                assert_eq!(path, storage.lists_path);
                assert_eq!(source.to_string(), expected);
            }
            other => panic!("Expected Deserialization error, got {other:?}"),
        }
    }

    #[test]
    fn load_lists_returns_io_error_without_trying_fallback_candidates() {
        let temp = TempDir::new().unwrap();
        let storage = storage(&temp);
        // Reading a directory produces a non-NotFound I/O error.
        std::fs::create_dir(&storage.lists_path).unwrap();
        write_manager(
            &storage.presave_lists_path,
            &manager_with_lists(&["Presaved"]),
        );

        match storage.load_lists() {
            Err(StorageError::Io { path, .. }) => {
                assert_eq!(path, storage.lists_path);
            }
            other => panic!("Expected Io error, got {other:?}"),
        }
    }

    #[test]
    fn load_lists_defaults_missing_format_version_to_one() {
        let temp = TempDir::new().unwrap();
        let storage = storage(&temp);
        write_file(
            &storage.lists_path,
            r#"{"lists":{"0":{"id":0,"name":"A","column_manager":{"columns":{},"next_id":0}}},"next_id":1}"#,
        );

        let manager = loaded_manager(storage.load_lists().unwrap());

        assert_eq!(manager.get_by_id(0).unwrap().get_name(), "A");
    }

    #[test]
    fn load_lists_returns_unsupported_version_without_fallback() {
        let temp = TempDir::new().unwrap();
        let storage = storage(&temp);
        write_file(
            &storage.lists_path,
            r#"{"format_version":2,"lists":{},"next_id":0}"#,
        );
        write_manager(
            &storage.presave_lists_path,
            &manager_with_lists(&["Presaved"]),
        );

        match storage.load_lists() {
            Err(StorageError::UnsupportedFormatVersion {
                path,
                version_found,
            }) => {
                assert_eq!(path, storage.lists_path);
                assert_eq!(version_found, 2);
            }
            other => panic!("Expected UnsupportedFormatVersion error, got {other:?}"),
        }
    }

    #[test]
    fn recovery_writes_recovered_data_to_lists_json() {
        let temp = TempDir::new().unwrap();
        let storage = storage(&temp);

        let mut saved = manager_with_lists(&["A", "B"]);
        saved.remove(0);
        write_manager(&storage.presave_lists_path, &saved);

        let (manager, source, _) = recovered_manager(storage.load_lists().unwrap());
        assert_eq!(source, storage.presave_lists_path);
        assert_eq!(manager.get_by_id(1).unwrap().get_name(), "B");

        let mut written = read_manager(&storage.lists_path);
        assert_eq!(written.get_by_id(1).unwrap().get_name(), "B");
        assert_eq!(written.add("C"), Ok(2));
    }

    #[test]
    fn recovery_does_not_change_existing_presave_lists_json() {
        let temp = TempDir::new().unwrap();
        let storage = storage(&temp);
        write_file(&storage.lists_path, "Invalid JSON");
        write_manager(&storage.presave_lists_path, &manager_with_lists(&["A"]));
        let presave_before = read_file(&storage.presave_lists_path);

        let (_, source, _) = recovered_manager(storage.load_lists().unwrap());
        assert_eq!(source, storage.presave_lists_path);

        assert_eq!(read_file(&storage.presave_lists_path), presave_before);
    }

    #[test]
    fn recovery_creates_missing_lists_json_from_valid_fallback() {
        let temp = TempDir::new().unwrap();
        let storage = storage(&temp);
        assert!(!storage.lists_path.exists());
        write_manager(&storage.startup_lists_path, &manager_with_lists(&["A"]));

        let (_, source, _) = recovered_manager(storage.load_lists().unwrap());
        assert_eq!(source, storage.startup_lists_path);

        assert!(storage.lists_path.exists());
        let written = read_manager(&storage.lists_path);
        assert_eq!(written.get_by_id(0).unwrap().get_name(), "A");
    }

    #[test]
    fn recovery_leaves_no_temp_lists_json_after_successful_write_back() {
        let temp = TempDir::new().unwrap();
        let storage = storage(&temp);
        write_manager(&storage.presave_lists_path, &manager_with_lists(&["A"]));

        recovered_manager(storage.load_lists().unwrap());

        assert!(!storage.temp_lists_path.exists());
    }

    #[test]
    fn recovery_returns_io_error_and_keeps_lists_json_when_write_back_fails() {
        let temp = TempDir::new().unwrap();
        let storage = storage(&temp);
        let corrupt_lists = "Invalid JSON";
        write_file(&storage.lists_path, corrupt_lists);
        write_manager(&storage.presave_lists_path, &manager_with_lists(&["A"]));
        std::fs::create_dir(&storage.temp_lists_path).unwrap();

        match storage.load_lists() {
            Err(StorageError::Io { path, .. }) => {
                assert_eq!(path, storage.temp_lists_path);
            }
            other => panic!("Expected Io error, got {other:?}"),
        }

        assert_eq!(read_file(&storage.lists_path), corrupt_lists);
    }

    #[test]
    fn recovery_keeps_a_copy_of_corrupt_lists_json() {
        let temp = TempDir::new().unwrap();
        let storage = storage(&temp);
        let corrupt_lists = "Invalid JSON";
        write_file(&storage.lists_path, corrupt_lists);
        write_manager(&storage.presave_lists_path, &manager_with_lists(&["A"]));

        let (_, _, kept_corrupt) = recovered_manager(storage.load_lists().unwrap());

        let copies = corrupt_copies(&storage);
        assert_eq!(copies.len(), 1);
        assert_eq!(kept_corrupt.as_ref(), Some(&copies[0]));
        assert_eq!(read_file(&copies[0]), corrupt_lists);
        let written = read_manager(&storage.lists_path);
        assert_eq!(written.get_by_id(0).unwrap().get_name(), "A");
        assert!(!storage.temp_corrupt_lists_path.exists());
    }

    #[test]
    fn recovery_makes_no_copy_when_lists_json_is_missing() {
        let temp = TempDir::new().unwrap();
        let storage = storage(&temp);
        write_manager(&storage.presave_lists_path, &manager_with_lists(&["A"]));

        let (_, _, kept_corrupt) = recovered_manager(storage.load_lists().unwrap());

        assert_eq!(kept_corrupt, None);
        assert!(corrupt_copies(&storage).is_empty());
    }

    #[test]
    fn recovery_returns_io_error_and_keeps_lists_json_when_copy_fails() {
        let temp = TempDir::new().unwrap();
        let storage = storage(&temp);
        let corrupt_lists = "Invalid JSON";
        write_file(&storage.lists_path, corrupt_lists);
        write_manager(&storage.presave_lists_path, &manager_with_lists(&["A"]));
        std::fs::create_dir(&storage.temp_corrupt_lists_path).unwrap();

        match storage.load_lists() {
            Err(StorageError::Io { path, .. }) => {
                assert_eq!(path, storage.temp_corrupt_lists_path);
            }
            other => panic!("Expected Io error, got {other:?}"),
        }

        assert_eq!(read_file(&storage.lists_path), corrupt_lists);
        assert!(corrupt_copies(&storage).is_empty());
    }

    #[test]
    fn load_lists_makes_no_copy_when_all_candidates_are_corrupt() {
        let temp = TempDir::new().unwrap();
        let storage = storage(&temp);
        let corrupt_lists = "Invalid JSON";
        write_file(&storage.lists_path, corrupt_lists);
        write_file(&storage.presave_lists_path, "Invalid JSON");
        write_file(&storage.startup_lists_path, "Invalid JSON");

        let result = storage.load_lists();

        assert!(matches!(result, Err(StorageError::Deserialization { .. })));
        assert_eq!(read_file(&storage.lists_path), corrupt_lists);
        assert!(corrupt_copies(&storage).is_empty());
    }

    #[test]
    fn read_only_load_works_while_another_storage_holds_the_lock() {
        let temp = TempDir::new().unwrap();
        let storage = storage(&temp);
        write_manager(&storage.lists_path, &manager_with_lists(&["A"]));

        let outcome = LocalStorage::load_lists_read_only_from(temp.path()).unwrap();

        let manager = loaded_manager(outcome);
        assert_eq!(manager.get_by_id(0).unwrap().get_name(), "A");
    }

    #[test]
    fn read_only_recovery_from_presave_does_not_change_the_directory() {
        let temp = TempDir::new().unwrap();
        let app_directory = create_app_directory(&temp);
        let presave_path = app_directory.join("presave_lists.json");
        write_file(&app_directory.join("lists.json"), "Invalid JSON");
        write_manager(&presave_path, &manager_with_lists(&["Presaved"]));
        let contents_before = directory_contents(&app_directory);

        match LocalStorage::load_lists_read_only_from(temp.path()).unwrap() {
            LoadOutcome::Recovered {
                manager,
                source,
                kept_corrupt,
                directory_sync,
            } => {
                assert_eq!(manager.get_by_id(0).unwrap().get_name(), "Presaved");
                assert_eq!(source, presave_path);
                assert_eq!(kept_corrupt, None);
                assert!(matches!(directory_sync, DirectorySync::Done));
            }
            other => panic!("Expected Recovered, got {other:?}"),
        }

        assert_eq!(directory_contents(&app_directory), contents_before);
    }

    #[test]
    fn read_only_recovery_from_startup_does_not_change_the_directory() {
        let temp = TempDir::new().unwrap();
        let app_directory = create_app_directory(&temp);
        let startup_path = app_directory.join("startup_lists.json");
        write_manager(&startup_path, &manager_with_lists(&["From startup"]));
        let contents_before = directory_contents(&app_directory);

        let outcome = LocalStorage::load_lists_read_only_from(temp.path()).unwrap();

        let (manager, source, _) = recovered_manager(outcome);
        assert_eq!(manager.get_by_id(0).unwrap().get_name(), "From startup");
        assert_eq!(source, startup_path);
        assert_eq!(directory_contents(&app_directory), contents_before);
    }

    #[test]
    fn read_only_load_returns_missing_and_does_not_create_the_directory() {
        let temp = TempDir::new().unwrap();

        let outcome = LocalStorage::load_lists_read_only_from(temp.path()).unwrap();

        assert!(matches!(outcome, LoadOutcome::Missing));
        assert!(!temp.path().join("todify").exists());
    }

    #[test]
    fn read_only_load_returns_first_deserialization_error_when_all_candidates_are_corrupt() {
        let temp = TempDir::new().unwrap();
        let app_directory = create_app_directory(&temp);
        let lists_path = app_directory.join("lists.json");
        write_file(&lists_path, "Invalid JSON");
        write_file(&app_directory.join("presave_lists.json"), "[]");
        write_file(&app_directory.join("startup_lists.json"), "{}");

        match LocalStorage::load_lists_read_only_from(temp.path()) {
            Err(StorageError::Deserialization { path, .. }) => assert_eq!(path, lists_path),
            other => panic!("Expected Deserialization error, got {other:?}"),
        }
    }

    #[test]
    fn read_only_load_returns_unsupported_version_without_fallback() {
        let temp = TempDir::new().unwrap();
        let app_directory = create_app_directory(&temp);
        let lists_path = app_directory.join("lists.json");
        write_file(
            &lists_path,
            r#"{"format_version":2,"lists":{},"next_id":0}"#,
        );
        write_manager(
            &app_directory.join("presave_lists.json"),
            &manager_with_lists(&["Presaved"]),
        );

        match LocalStorage::load_lists_read_only_from(temp.path()) {
            Err(StorageError::UnsupportedFormatVersion {
                path,
                version_found,
            }) => {
                assert_eq!(path, lists_path);
                assert_eq!(version_found, 2);
            }
            other => panic!("Expected UnsupportedFormatVersion error, got {other:?}"),
        }
    }

    /// Reads the lists in `data_directory` without the lock until `stop` is set or
    /// `deadline` passes, and returns the number of reads. Sends to `started` after the
    /// first one.
    ///
    /// Returns a description of the first read that does not give [`LoadOutcome::Loaded`].
    fn read_until_stopped(
        data_directory: &Path,
        stop: &AtomicBool,
        deadline: Instant,
        started: Sender<()>,
    ) -> Result<u32, String> {
        let mut reads = 0;

        while !stop.load(Ordering::Relaxed) && Instant::now() < deadline {
            match LocalStorage::load_lists_read_only_from(data_directory) {
                Ok(LoadOutcome::Loaded(_)) => reads += 1,
                other => return Err(format!("after {reads} good reads: {other:?}")),
            }

            if reads == 1 {
                // Fails only when nothing waits for it any more.
                let _ = started.send(());
            }
        }

        Ok(reads)
    }

    #[test]
    fn saving_works_while_the_lists_are_read_without_the_lock() {
        const SAVES: usize = 50;

        let temp = TempDir::new().unwrap();
        let storage = storage(&temp);
        let managers = [manager_with_lists(&["A"]), manager_with_lists(&["B"])];
        // The reader needs a `lists.json` from its first read on.
        storage.save_lists(&managers[0]).unwrap();

        let stop = AtomicBool::new(false);
        let deadline = Instant::now() + Duration::from_secs(30);
        let (started, first_read) = mpsc::channel();

        // Nothing in the scope panics before `stop` is set, so the reader always ends.
        let (saves, reads) = thread::scope(|scope| {
            let reader = scope.spawn(|| read_until_stopped(temp.path(), &stop, deadline, started));

            // Without the wait, all the saves could end before the first read. An error
            // means that the reader failed, and its result tells why.
            let _ = first_read.recv_timeout(Duration::from_secs(5));

            let saves = managers
                .iter()
                .cycle()
                .take(SAVES)
                .take_while(|_| Instant::now() < deadline)
                .try_fold(0, |saved, manager| {
                    storage.save_lists(manager).map(|_| saved + 1)
                });

            stop.store(true, Ordering::Relaxed);

            (saves, reader.join())
        });

        assert!(
            matches!((&saves, &reads), (Ok(SAVES), Ok(Ok(1..)))),
            "saves: {saves:?}, reads: {reads:?}"
        );
    }

    #[test]
    fn save_lists_saves_data_that_can_be_loaded_back_with_next_id() {
        let temp = TempDir::new().unwrap();
        let storage = storage(&temp);
        let mut saved = manager_with_lists(&["A", "B"]);
        saved.remove(0);

        storage.save_lists(&saved).unwrap();

        let mut loaded = loaded_manager(storage.load_lists().unwrap());
        assert_eq!(loaded.get_by_id(1).unwrap().get_name(), "B");
        assert_eq!(loaded.add("C"), Ok(2));
    }

    #[test]
    fn save_lists_copies_existing_lists_json_to_presave_before_saving() {
        let temp = TempDir::new().unwrap();
        let storage = storage(&temp);
        write_manager(&storage.lists_path, &manager_with_lists(&["Old"]));
        let lists_before = read_file(&storage.lists_path);

        storage.save_lists(&manager_with_lists(&["New"])).unwrap();

        assert_eq!(read_file(&storage.presave_lists_path), lists_before);
        let written = read_manager(&storage.lists_path);
        assert_eq!(written.get_by_id(0).unwrap().get_name(), "New");
    }

    #[test]
    fn save_lists_does_not_create_presave_when_lists_json_is_missing() {
        let temp = TempDir::new().unwrap();
        let storage = storage(&temp);

        storage.save_lists(&manager_with_lists(&["A"])).unwrap();

        assert!(!storage.presave_lists_path.exists());
        let written = read_manager(&storage.lists_path);
        assert_eq!(written.get_by_id(0).unwrap().get_name(), "A");
    }

    #[test]
    fn save_lists_leaves_no_temp_lists_json_after_successful_save() {
        let temp = TempDir::new().unwrap();
        let storage = storage(&temp);

        storage.save_lists(&manager_with_lists(&["A"])).unwrap();

        assert!(!storage.temp_lists_path.exists());
    }

    #[test]
    fn save_lists_returns_io_error_and_keeps_lists_json_when_write_fails() {
        let temp = TempDir::new().unwrap();
        let storage = storage(&temp);
        write_manager(&storage.lists_path, &manager_with_lists(&["Old"]));
        let lists_before = read_file(&storage.lists_path);
        std::fs::create_dir(&storage.temp_lists_path).unwrap();

        match storage.save_lists(&manager_with_lists(&["New"])) {
            Err(StorageError::Io { path, .. }) => {
                assert_eq!(path, storage.temp_lists_path);
            }
            other => panic!("Expected Io error, got {other:?}"),
        }

        assert_eq!(read_file(&storage.lists_path), lists_before);
    }

    #[test]
    fn save_lists_keeps_last_good_presave_when_lists_json_is_corrupt() {
        let temp = TempDir::new().unwrap();
        let storage = storage(&temp);
        write_file(&storage.lists_path, "Invalid JSON");
        write_manager(
            &storage.presave_lists_path,
            &manager_with_lists(&["Presaved"]),
        );
        let presave_before = read_file(&storage.presave_lists_path);

        storage.save_lists(&manager_with_lists(&["New"])).unwrap();

        assert_eq!(read_file(&storage.presave_lists_path), presave_before);
        let written = read_manager(&storage.lists_path);
        assert_eq!(written.get_by_id(0).unwrap().get_name(), "New");
        assert!(!storage.temp_presave_lists_path.exists());
    }

    #[test]
    fn save_lists_skips_presave_backup_for_future_format_version() {
        let temp = TempDir::new().unwrap();
        let storage = storage(&temp);
        write_file(
            &storage.lists_path,
            r#"{"format_version":2,"lists":{},"next_id":0}"#,
        );
        write_manager(
            &storage.presave_lists_path,
            &manager_with_lists(&["Presaved"]),
        );
        let presave_before = read_file(&storage.presave_lists_path);

        storage.save_lists(&manager_with_lists(&["New"])).unwrap();

        assert_eq!(read_file(&storage.presave_lists_path), presave_before);
        let written = read_manager(&storage.lists_path);
        assert_eq!(written.get_by_id(0).unwrap().get_name(), "New");
        assert!(!storage.temp_presave_lists_path.exists());
    }

    #[test]
    fn save_lists_returns_io_error_and_keeps_files_when_temp_presave_is_blocked() {
        let temp = TempDir::new().unwrap();
        let storage = storage(&temp);
        write_manager(&storage.lists_path, &manager_with_lists(&["Old"]));
        write_manager(
            &storage.presave_lists_path,
            &manager_with_lists(&["Presaved"]),
        );
        let lists_before = read_file(&storage.lists_path);
        let presave_before = read_file(&storage.presave_lists_path);
        std::fs::create_dir(&storage.temp_presave_lists_path).unwrap();

        match storage.save_lists(&manager_with_lists(&["New"])) {
            Err(StorageError::Io { path, .. }) => {
                assert_eq!(path, storage.temp_presave_lists_path);
            }
            other => panic!("Expected Io error, got {other:?}"),
        }

        assert_eq!(read_file(&storage.lists_path), lists_before);
        assert_eq!(read_file(&storage.presave_lists_path), presave_before);
    }

    #[test]
    fn save_lists_leaves_no_temp_presave_after_successful_backup() {
        let temp = TempDir::new().unwrap();
        let storage = storage(&temp);
        write_manager(&storage.lists_path, &manager_with_lists(&["Old"]));

        storage.save_lists(&manager_with_lists(&["New"])).unwrap();

        assert!(storage.presave_lists_path.exists());
        assert!(!storage.temp_presave_lists_path.exists());
    }

    #[test]
    fn save_lists_keeps_a_copy_of_corrupt_lists_json() {
        let temp = TempDir::new().unwrap();
        let storage = storage(&temp);
        let corrupt_lists = "Invalid JSON";
        write_file(&storage.lists_path, corrupt_lists);

        storage.save_lists(&manager_with_lists(&["New"])).unwrap();

        let copies = corrupt_copies(&storage);
        assert_eq!(copies.len(), 1);
        assert_eq!(read_file(&copies[0]), corrupt_lists);
        let written = read_manager(&storage.lists_path);
        assert_eq!(written.get_by_id(0).unwrap().get_name(), "New");
        assert!(!storage.temp_corrupt_lists_path.exists());
    }

    #[test]
    fn save_lists_keeps_a_copy_of_lists_json_with_future_format_version() {
        let temp = TempDir::new().unwrap();
        let storage = storage(&temp);
        let future_lists = r#"{"format_version":2,"lists":{},"next_id":0}"#;
        write_file(&storage.lists_path, future_lists);

        storage.save_lists(&manager_with_lists(&["New"])).unwrap();

        let copies = corrupt_copies(&storage);
        assert_eq!(copies.len(), 1);
        assert_eq!(read_file(&copies[0]), future_lists);
        let written = read_manager(&storage.lists_path);
        assert_eq!(written.get_by_id(0).unwrap().get_name(), "New");
        assert!(!storage.temp_corrupt_lists_path.exists());
    }

    #[test]
    fn save_lists_makes_no_copy_when_lists_json_is_valid() {
        let temp = TempDir::new().unwrap();
        let storage = storage(&temp);
        write_manager(&storage.lists_path, &manager_with_lists(&["Old"]));

        storage.save_lists(&manager_with_lists(&["New"])).unwrap();

        assert!(corrupt_copies(&storage).is_empty());
    }

    #[test]
    fn save_lists_makes_no_copy_when_lists_json_is_missing() {
        let temp = TempDir::new().unwrap();
        let storage = storage(&temp);

        storage.save_lists(&manager_with_lists(&["New"])).unwrap();

        assert!(corrupt_copies(&storage).is_empty());
    }

    #[test]
    fn save_lists_keeps_one_copy_of_corrupt_lists_json_across_two_saves() {
        let temp = TempDir::new().unwrap();
        let storage = storage(&temp);
        let corrupt_lists = "Invalid JSON";
        write_file(&storage.lists_path, corrupt_lists);

        storage.save_lists(&manager_with_lists(&["One"])).unwrap();
        storage.save_lists(&manager_with_lists(&["Two"])).unwrap();

        let copies = corrupt_copies(&storage);
        assert_eq!(copies.len(), 1);
        assert_eq!(read_file(&copies[0]), corrupt_lists);
    }

    #[test]
    fn save_lists_returns_io_error_and_keeps_files_when_copy_fails() {
        let temp = TempDir::new().unwrap();
        let storage = storage(&temp);
        let corrupt_lists = "Invalid JSON";
        write_file(&storage.lists_path, corrupt_lists);
        write_manager(
            &storage.presave_lists_path,
            &manager_with_lists(&["Presaved"]),
        );
        let presave_before = read_file(&storage.presave_lists_path);
        std::fs::create_dir(&storage.temp_corrupt_lists_path).unwrap();

        match storage.save_lists(&manager_with_lists(&["New"])) {
            Err(StorageError::Io { path, .. }) => {
                assert_eq!(path, storage.temp_corrupt_lists_path);
            }
            other => panic!("Expected Io error, got {other:?}"),
        }

        assert_eq!(read_file(&storage.lists_path), corrupt_lists);
        assert_eq!(read_file(&storage.presave_lists_path), presave_before);
        assert!(corrupt_copies(&storage).is_empty());
    }

    #[test]
    fn save_lists_produces_identical_text_across_two_saves() {
        let temp = TempDir::new().unwrap();
        let storage = storage(&temp);
        let manager = manager_with_lists(&["A", "B", "C"]);

        storage.save_lists(&manager).unwrap();
        let first = read_file(&storage.lists_path);

        storage.save_lists(&manager).unwrap();
        let second = read_file(&storage.lists_path);

        assert_eq!(first, second);
    }

    #[test]
    fn save_lists_writes_format_version_and_lists_in_id_order() {
        let temp = TempDir::new().unwrap();
        let storage = storage(&temp);

        storage
            .save_lists(&manager_with_lists(&["A", "B"]))
            .unwrap();

        let expected = concat!(
            r#"{"format_version":1,"lists":{"#,
            r#""0":{"id":0,"name":"A","column_manager":{"columns":{},"next_id":0}},"#,
            r#""1":{"id":1,"name":"B","column_manager":{"columns":{},"next_id":0}}}"#,
            r#","next_id":2}"#,
        );
        assert_eq!(read_file(&storage.lists_path), expected);
    }

    #[test]
    fn save_lists_does_not_change_startup_snapshot() {
        let temp = TempDir::new().unwrap();
        let storage = storage(&temp);
        storage
            .save_startup_snapshot(&manager_with_lists(&["Startup"]))
            .unwrap();
        let startup_before = read_file(&storage.startup_lists_path);
        write_manager(&storage.lists_path, &manager_with_lists(&["Old"]));

        storage.save_lists(&manager_with_lists(&["New"])).unwrap();

        assert_eq!(read_file(&storage.startup_lists_path), startup_before);
    }

    #[test]
    fn save_startup_snapshot_saves_data_that_can_be_read_back_with_next_id() {
        let temp = TempDir::new().unwrap();
        let storage = storage(&temp);
        let mut saved = manager_with_lists(&["A", "B"]);
        saved.remove(0);

        storage.save_startup_snapshot(&saved).unwrap();

        let mut written = read_manager(&storage.startup_lists_path);
        assert_eq!(written.get_by_id(1).unwrap().get_name(), "B");
        assert_eq!(written.add("C"), Ok(2));
    }

    #[test]
    fn save_startup_snapshot_writes_format_version_and_lists_in_id_order() {
        let temp = TempDir::new().unwrap();
        let storage = storage(&temp);

        storage
            .save_startup_snapshot(&manager_with_lists(&["A", "B"]))
            .unwrap();

        let expected = concat!(
            r#"{"format_version":1,"lists":{"#,
            r#""0":{"id":0,"name":"A","column_manager":{"columns":{},"next_id":0}},"#,
            r#""1":{"id":1,"name":"B","column_manager":{"columns":{},"next_id":0}}}"#,
            r#","next_id":2}"#,
        );
        assert_eq!(read_file(&storage.startup_lists_path), expected);
    }

    #[test]
    fn save_startup_snapshot_does_not_change_lists_or_presave() {
        let temp = TempDir::new().unwrap();
        let storage = storage(&temp);
        write_manager(&storage.lists_path, &manager_with_lists(&["Current"]));
        write_manager(
            &storage.presave_lists_path,
            &manager_with_lists(&["Presaved"]),
        );
        let lists_before = read_file(&storage.lists_path);
        let presave_before = read_file(&storage.presave_lists_path);

        storage
            .save_startup_snapshot(&manager_with_lists(&["Startup"]))
            .unwrap();

        assert_eq!(read_file(&storage.lists_path), lists_before);
        assert_eq!(read_file(&storage.presave_lists_path), presave_before);
    }

    #[test]
    fn save_startup_snapshot_does_not_create_lists_or_presave_when_missing() {
        let temp = TempDir::new().unwrap();
        let storage = storage(&temp);

        storage
            .save_startup_snapshot(&manager_with_lists(&["Startup"]))
            .unwrap();

        assert!(!storage.lists_path.exists());
        assert!(!storage.presave_lists_path.exists());
    }

    #[test]
    fn save_startup_snapshot_leaves_no_temp_file_after_successful_save() {
        let temp = TempDir::new().unwrap();
        let storage = storage(&temp);

        storage
            .save_startup_snapshot(&manager_with_lists(&["A"]))
            .unwrap();

        assert!(storage.startup_lists_path.exists());
        assert!(!storage.temp_startup_lists_path.exists());
    }

    #[test]
    fn save_startup_snapshot_returns_io_error_and_keeps_previous_snapshot_when_write_fails() {
        let temp = TempDir::new().unwrap();
        let storage = storage(&temp);
        storage
            .save_startup_snapshot(&manager_with_lists(&["Old"]))
            .unwrap();
        let startup_before = read_file(&storage.startup_lists_path);
        std::fs::create_dir(&storage.temp_startup_lists_path).unwrap();

        match storage.save_startup_snapshot(&manager_with_lists(&["New"])) {
            Err(StorageError::Io { path, .. }) => {
                assert_eq!(path, storage.temp_startup_lists_path);
            }
            other => panic!("Expected Io error, got {other:?}"),
        }

        assert_eq!(read_file(&storage.startup_lists_path), startup_before);
    }

    #[test]
    fn save_startup_snapshot_replaces_existing_snapshot() {
        let temp = TempDir::new().unwrap();
        let storage = storage(&temp);

        storage
            .save_startup_snapshot(&manager_with_lists(&["Old"]))
            .unwrap();
        storage
            .save_startup_snapshot(&manager_with_lists(&["New"]))
            .unwrap();

        let written = read_manager(&storage.startup_lists_path);
        assert_eq!(written.get_by_id(0).unwrap().get_name(), "New");
    }

    #[test]
    fn load_lists_reads_a_file_saved_before_card_properties() {
        let temp = TempDir::new().unwrap();
        let storage = storage(&temp);
        write_file(
            &storage.lists_path,
            concat!(
                r#"{"format_version":1,"lists":{"0":{"id":0,"name":"A","column_manager":"#,
                r#"{"columns":{"0":{"id":0,"name":"Column","column_place":0,"card_manager":"#,
                r#"{"cards":{"0":{"id":0,"name":"Card","description":"Text","card_place":0}},"#,
                r#""next_id":1}}},"next_id":1}}},"next_id":1}"#,
            ),
        );

        let mut manager = loaded_manager(storage.load_lists().unwrap());

        let list = manager.get_mut_by_id(0).unwrap();
        assert!(list.get_all_properties().is_empty());
        let card = list.get_card_by_id(0, 0).unwrap();
        assert_eq!(card.get_description(), "Text");
        assert_eq!(card.get_value(0), None);
        assert_eq!(list.add_property("Notes", PropertyKind::Text, &[]), Ok(0));
    }

    #[test]
    fn save_lists_keeps_property_definitions_values_and_id_counters() {
        let temp = TempDir::new().unwrap();
        let storage = storage(&temp);
        let mut saved = manager_with_lists(&["A"]);
        let list = saved.get_mut_by_id(0).unwrap();
        let column_id = list.add_column("Column").unwrap();
        let card_id = list.add_card(column_id, "Card").unwrap();
        let date = PropertyValue::parse(PropertyKind::Date, "2026-12-31")
            .unwrap()
            .unwrap();
        let values = [
            (
                PropertyKind::Text,
                PropertyValue::Text(String::from("Notes")),
            ),
            (PropertyKind::Number, PropertyValue::Number(i64::MIN)),
            (PropertyKind::Date, date),
            (
                PropertyKind::Priority,
                PropertyValue::Priority(Priority::Medium),
            ),
            (PropertyKind::Bool, PropertyValue::Bool(true)),
        ];
        for (kind, value) in values {
            let id = list.add_property("Name", kind, &[]).unwrap();
            list.set_card_value(column_id, card_id, id, Some(value))
                .unwrap();
        }
        let new_option = |name: &str| OptionDraft {
            id: None,
            name: name.to_owned(),
        };
        let kept_option = |id, name: &str| OptionDraft {
            id: Some(id),
            name: name.to_owned(),
        };
        let status = list
            .add_property(
                "Status",
                PropertyKind::Choice,
                &[new_option("Open"), new_option("Done"), new_option("Old")],
            )
            .unwrap();
        // Reorders the options and removes the last one, so the option counter is ahead.
        let options = [kept_option(1, "Done"), kept_option(0, "Open")];
        list.update_property(status, "Status", &options).unwrap();
        list.set_card_value(column_id, card_id, status, Some(PropertyValue::Choice(1)))
            .unwrap();
        // Puts the property counter ahead too.
        let removed = list
            .add_property("Removed", PropertyKind::Text, &[])
            .unwrap();
        list.remove_property(removed).unwrap();

        storage.save_lists(&saved).unwrap();
        let mut loaded = loaded_manager(storage.load_lists().unwrap());

        let saved_list = saved.get_by_id(0).unwrap();
        let loaded_list = loaded.get_mut_by_id(0).unwrap();
        assert_eq!(
            loaded_list.get_all_properties(),
            saved_list.get_all_properties()
        );
        let saved_card = saved_list.get_card_by_id(column_id, card_id).unwrap();
        let loaded_card = loaded_list.get_card_by_id(column_id, card_id).unwrap();
        for property in saved_list.get_all_properties() {
            let id = property.get_id();
            assert!(saved_card.get_value(id).is_some());
            assert_eq!(loaded_card.get_value(id), saved_card.get_value(id));
        }
        let options = [kept_option(1, "Done"), new_option("Blocked")];
        loaded_list
            .update_property(status, "Status", &options)
            .unwrap();
        let property = loaded_list.get_property_by_id(status).unwrap();
        assert_eq!(property.get_options()[1].get_id(), 3);
        assert_eq!(
            loaded_list.add_property("Next", PropertyKind::Text, &[]),
            Ok(removed + 1)
        );
    }

    #[test]
    fn save_lists_keeps_the_property_id_counter_without_properties() {
        let temp = TempDir::new().unwrap();
        let storage = storage(&temp);
        let mut saved = manager_with_lists(&["A"]);
        let list = saved.get_mut_by_id(0).unwrap();
        let id = list.add_property("Notes", PropertyKind::Text, &[]).unwrap();
        list.remove_property(id).unwrap();

        storage.save_lists(&saved).unwrap();
        let mut loaded = loaded_manager(storage.load_lists().unwrap());

        let loaded_list = loaded.get_mut_by_id(0).unwrap();
        assert_eq!(
            loaded_list.add_property("Next", PropertyKind::Text, &[]),
            Ok(id + 1)
        );
    }

    #[test]
    fn save_lists_keeps_the_card_sorting() {
        let temp = TempDir::new().unwrap();
        let storage = storage(&temp);
        let mut saved = manager_with_lists(&["A"]);
        let list = saved.get_mut_by_id(0).unwrap();
        let property_id = list.add_property("Notes", PropertyKind::Text, &[]).unwrap();
        let sort = Some(CardSort {
            property_id,
            direction: SortDirection::Descending,
        });
        list.set_card_sort(sort).unwrap();

        storage.save_lists(&saved).unwrap();
        let loaded = loaded_manager(storage.load_lists().unwrap());

        assert_eq!(loaded.get_by_id(0).unwrap().get_card_sort(), sort);
    }

    #[test]
    fn save_lists_writes_no_sorting_field_for_a_list_without_sorting() {
        let temp = TempDir::new().unwrap();
        let storage = storage(&temp);
        let mut saved = manager_with_lists(&["A"]);
        let list = saved.get_mut_by_id(0).unwrap();
        let property_id = list.add_property("Notes", PropertyKind::Text, &[]).unwrap();
        list.set_card_sort(Some(CardSort {
            property_id,
            direction: SortDirection::Ascending,
        }))
        .unwrap();
        list.set_card_sort(None).unwrap();

        storage.save_lists(&saved).unwrap();

        assert!(!read_file(&storage.lists_path).contains("card_sort"));
    }

    #[test]
    fn load_lists_reads_a_file_saved_before_card_sorting() {
        let temp = TempDir::new().unwrap();
        let storage = storage(&temp);
        write_file(
            &storage.lists_path,
            concat!(
                r#"{"format_version":1,"lists":{"0":{"id":0,"name":"A","column_manager":"#,
                r#"{"columns":{},"next_id":0},"property_manager":{"properties":{"0":"#,
                r#"{"id":0,"name":"Notes","kind":"Text","options":[],"next_option_id":0}},"#,
                r#""next_id":1}}},"next_id":1}"#,
            ),
        );

        let manager = loaded_manager(storage.load_lists().unwrap());

        let list = manager.get_by_id(0).unwrap();
        assert_eq!(list.get_all_properties().len(), 1);
        assert_eq!(list.get_card_sort(), None);
    }

    #[test]
    fn load_lists_treats_sorting_by_a_missing_property_as_no_sorting() {
        let temp = TempDir::new().unwrap();
        let storage = storage(&temp);
        // There is no property 7.
        write_file(
            &storage.lists_path,
            concat!(
                r#"{"format_version":1,"lists":{"0":{"id":0,"name":"A","column_manager":"#,
                r#"{"columns":{},"next_id":0},"#,
                r#""card_sort":{"property_id":7,"direction":"Ascending"}}},"next_id":1}"#,
            ),
        );

        let manager = loaded_manager(storage.load_lists().unwrap());

        assert_eq!(manager.get_by_id(0).unwrap().get_card_sort(), None);
        storage.save_lists(&manager).unwrap();
    }

    #[test]
    fn load_lists_accepts_values_that_no_definition_matches() {
        let temp = TempDir::new().unwrap();
        let storage = storage(&temp);
        // Property 0 has no option 5, and there are no properties 7 to 10.
        write_file(
            &storage.lists_path,
            concat!(
                r#"{"format_version":1,"lists":{"0":{"id":0,"name":"A","column_manager":"#,
                r#"{"columns":{"0":{"id":0,"name":"Column","column_place":0,"card_manager":"#,
                r#"{"cards":{"0":{"id":0,"name":"Card","description":"","card_place":0,"#,
                r#""values":{"0":{"Choice":5},"7":{"Text":"A"},"8":{"Number":1},"#,
                r#""9":{"Date":"2026-12-31"},"10":{"Priority":"High"}}}},"#,
                r#""next_id":1}}},"next_id":1},"#,
                r#""property_manager":{"properties":{"0":{"id":0,"name":"Status","#,
                r#""kind":"Choice","options":[{"id":0,"name":"Open"}],"next_option_id":1}},"#,
                r#""next_id":1}}},"next_id":1}"#,
            ),
        );

        let mut manager = loaded_manager(storage.load_lists().unwrap());

        let list = manager.get_mut_by_id(0).unwrap();
        let card = list.get_card_by_id(0, 0).unwrap();
        assert_eq!(card.get_value(0), Some(&PropertyValue::Choice(5)));
        assert_eq!(
            card.get_value(10),
            Some(&PropertyValue::Priority(Priority::High))
        );
        assert_eq!(list.count_cards_with_option(7, 0), 0);
        assert_eq!(
            list.set_card_value(0, 0, 7, None),
            Err(PropertyError::PropertyNotFound)
        );
        let kept = OptionDraft {
            id: Some(0),
            name: String::from("Open"),
        };
        list.update_property(0, "Status", &[kept]).unwrap();
        assert_eq!(list.get_card_by_id(0, 0).unwrap().get_value(0), None);
        storage.save_lists(&manager).unwrap();
    }
}
