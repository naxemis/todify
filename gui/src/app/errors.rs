// Copyright (c) 2026 naxemis
// AGPL 3.0

//! The technical details of the errors, which the error dialog and the toast
//! hide behind "More details". Their `{source}` is a message of the system or
//! of `serde_json`, so the catalog does not translate it.

use std::fmt::Display;
use std::path::Path;

use todify_core::errors::storage_error::StorageError;
use todify_core::errors::transfer_error::TransferError;

use crate::locale::{fill, texts};

/// The technical detail of `error`, which the error dialog and the toast hide
/// behind "More details". Every variant is listed, so a new one does not
/// compile without a decision.
pub(super) fn error_detail(error: &StorageError) -> String {
    let details = &texts().error_details;

    match error {
        StorageError::Io { path, source } => path_and_source(path, source),
        StorageError::Serialization { source } => source.to_string(),
        StorageError::Deserialization { path, source } => path_and_source(path, source),
        StorageError::DataDirectoryNotFound => details.data_directory_not_found.clone(),
        StorageError::UnsupportedFormatVersion {
            path,
            version_found,
        } => fill(
            &details.unsupported_format_version,
            &[
                ("path", &path.display().to_string()),
                ("version_found", &version_found.to_string()),
            ],
        ),
        StorageError::LockedByAnotherInstance { path } => {
            with_path(&details.locked_by_another_instance, path)
        }
    }
}

/// The technical detail of `error`, a failed move of lists to or from a file,
/// which the error dialog hides behind "More details". Every variant is listed,
/// so a new one does not compile without a decision.
pub(super) fn transfer_error_detail(error: &TransferError) -> String {
    let details = &texts().error_details;

    match error {
        TransferError::Storage(storage_error) => error_detail(storage_error),
        TransferError::InsideDataDirectory { path } => {
            with_path(&details.inside_data_directory, path)
        }
        TransferError::NoLists { path } => with_path(&details.no_lists, path),
        TransferError::InconsistentLists { path } => with_path(&details.inconsistent_lists, path),
        TransferError::ListIdLimitReached => details.list_id_limit_reached.clone(),
    }
}

/// The detail of an error that `source` caused at `path`.
fn path_and_source(path: &Path, source: &impl Display) -> String {
    fill(
        &texts().error_details.path_and_source,
        &[
            ("path", &path.display().to_string()),
            ("source", &source.to_string()),
        ],
    )
}

/// `template` with `path` as its `{path}`.
fn with_path(template: &str, path: &Path) -> String {
    fill(template, &[("path", &path.display().to_string())])
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io;
    use std::path::PathBuf;

    #[test]
    fn io_error_detail_has_the_path_and_the_system_message() {
        let error = StorageError::Io {
            path: PathBuf::from("lists.json"),
            source: io::Error::other("Permission denied"),
        };

        assert_eq!(error_detail(&error), "lists.json: Permission denied");
    }

    #[test]
    fn deserialization_error_detail_has_the_path_and_the_parser_message() {
        let source = serde_json::from_str::<serde_json::Value>("Invalid JSON").unwrap_err();
        let expected = format!("lists.json: {source}");
        let error = StorageError::Deserialization {
            path: PathBuf::from("lists.json"),
            source,
        };

        assert_eq!(error_detail(&error), expected);
    }

    #[test]
    fn missing_data_directory_detail_says_so() {
        assert_eq!(
            error_detail(&StorageError::DataDirectoryNotFound),
            "The system data folder could not be found."
        );
    }

    #[test]
    fn unsupported_version_detail_has_the_path_and_the_version() {
        let error = StorageError::UnsupportedFormatVersion {
            path: PathBuf::from("lists.json"),
            version_found: 7,
        };

        assert_eq!(
            error_detail(&error),
            "lists.json: format version 7 is not supported"
        );
    }

    #[test]
    fn locked_storage_detail_has_the_path_and_says_it_is_locked() {
        let error = StorageError::LockedByAnotherInstance {
            path: PathBuf::from("todify.lock"),
        };

        assert_eq!(
            error_detail(&error),
            "todify.lock: locked by another instance"
        );
    }

    #[test]
    fn every_transfer_error_has_its_detail() {
        let path = || PathBuf::from("export.json");
        let cases = [
            (
                TransferError::Storage(StorageError::Io {
                    path: path(),
                    source: io::Error::other("Permission denied"),
                }),
                "export.json: Permission denied",
            ),
            (
                TransferError::InsideDataDirectory { path: path() },
                "export.json: an export cannot go into the data folder of Todify",
            ),
            (
                TransferError::NoLists { path: path() },
                "export.json: the file holds no list",
            ),
            (
                TransferError::InconsistentLists { path: path() },
                "export.json: the lists in the file contradict themselves",
            ),
            (
                TransferError::ListIdLimitReached,
                "There are not enough list IDs left for the imported lists.",
            ),
        ];

        for (error, detail) in cases {
            assert_eq!(transfer_error_detail(&error), detail);
        }
    }
}
