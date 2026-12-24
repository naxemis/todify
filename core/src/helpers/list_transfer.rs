// Copyright (c) 2026 naxemis
// AGPL 3.0

use crate::errors::transfer_error::TransferError;
use crate::helpers::local_storage::LocalStorage;
use crate::managers::list_manager::ListManager;
use dirs::data_dir;
use std::path::{Path, PathBuf};

/// Appended to the name of the export target to get the name of the temporary file.
const TEMP_SUFFIX: &str = ".todify-tmp";

/// Writes the lists of `manager` to the file at `target`, in the layout of `lists.json`.
/// To export one list, pass the result of [`ListManager::with_only`].
///
/// No storage is created and no lock is taken, so this also works while another instance
/// holds the lock.
///
/// An existing `target` is replaced. The data is written to a temporary file next to it
/// first, so `target` keeps its previous content if the export fails. The path is used as
/// given: no extension is added.
///
/// Returns [`TransferError::InsideDataDirectory`] if `target` is directly in the `todify`
/// data directory, where it could overwrite `lists.json` or a backup of it, or
/// [`TransferError::Storage`] if the lists cannot be serialized or the file cannot be
/// written.
pub fn export_lists(manager: &ListManager, target: &Path) -> Result<(), TransferError> {
    export_lists_with_data_directory(manager, target, data_dir().as_deref())
}

/// Does the work of [`export_lists`], protecting the `todify` subdirectory of
/// `data_directory`. `None` means that the data directory cannot be determined. This lets
/// tests run against a temporary directory.
fn export_lists_with_data_directory(
    manager: &ListManager,
    target: &Path,
    data_directory: Option<&Path>,
) -> Result<(), TransferError> {
    let is_inside_data_directory = data_directory.is_some_and(|data_directory| {
        let app_directory = data_directory.join(LocalStorage::APP_DIRECTORY_NAME);
        is_directly_in(target, &app_directory)
    });
    if is_inside_data_directory {
        return Err(TransferError::InsideDataDirectory {
            path: target.to_path_buf(),
        });
    }

    let mut temp = target.as_os_str().to_owned();
    temp.push(TEMP_SUFFIX);
    let temp = PathBuf::from(temp);

    let data = LocalStorage::serialize_lists(manager).map_err(TransferError::Storage)?;

    // The directory of `target` is not synced, unlike after a save: an export is not
    // application data, and the lists it was made from stay where they are.
    LocalStorage::replace_atomically(data.as_bytes(), &temp, target).map_err(TransferError::Storage)
}

/// Whether the file at `path` is directly in `directory`. The file does not have to exist.
///
/// Both directories are compared in their canonical form, so different spellings of one
/// directory match. Returns `false` if either of them cannot be canonicalized, for example
/// because it does not exist.
fn is_directly_in(path: &Path, directory: &Path) -> bool {
    let Some(parent) = path.parent() else {
        return false;
    };
    // The parent of a bare file name is empty, which stands for the current directory.
    let parent = if parent.as_os_str().is_empty() {
        Path::new(".")
    } else {
        parent
    };

    match (parent.canonicalize(), directory.canonicalize()) {
        (Ok(parent), Ok(directory)) => parent == directory,
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::errors::storage_error::StorageError;
    use crate::helpers::load_outcome::LoadOutcome;
    use crate::models::card_sort::{CardSort, SortDirection};
    use crate::models::property::{OptionDraft, PropertyKind};
    use crate::models::property_value::PropertyValue;
    use tempfile::TempDir;

    fn manager_with_lists(names: &[&str]) -> ListManager {
        let mut manager = ListManager::new();

        for name in names {
            manager.add(name).unwrap();
        }

        manager
    }

    fn read_file(path: &Path) -> String {
        std::fs::read_to_string(path).unwrap()
    }

    /// Loads `file` as the `lists.json` of a new storage.
    fn load_as_lists_json(file: &Path) -> ListManager {
        let temp = TempDir::new().unwrap();
        let storage = LocalStorage::with_data_directory(temp.path().to_path_buf()).unwrap();
        std::fs::copy(file, temp.path().join("todify").join("lists.json")).unwrap();

        match storage.load_lists().unwrap() {
            LoadOutcome::Loaded(manager) => manager,
            other => panic!("Expected Loaded, got {other:?}"),
        }
    }

    #[test]
    fn exported_lists_can_be_loaded_with_all_their_content() {
        let temp = TempDir::new().unwrap();
        let target = temp.path().join("export.json");
        let mut manager = manager_with_lists(&["A", "B"]);
        let list = manager.get_mut_by_id(0).unwrap();
        let first_column = list.add_column("First").unwrap();
        let second_column = list.add_column("Second").unwrap();
        let card_id = list.add_card(first_column, "Card").unwrap();
        list.change_card_description(first_column, card_id, "Description")
            .unwrap();
        let notes = list.add_property("Notes", PropertyKind::Text, &[]).unwrap();
        let text = PropertyValue::Text(String::from("Text"));
        list.set_card_value(first_column, card_id, notes, Some(text.clone()))
            .unwrap();
        let option = OptionDraft {
            id: None,
            name: String::from("Open"),
        };
        let status = list
            .add_property("Status", PropertyKind::Choice, &[option])
            .unwrap();
        list.set_card_value(
            first_column,
            card_id,
            status,
            Some(PropertyValue::Choice(0)),
        )
        .unwrap();
        let sort = Some(CardSort {
            property_id: status,
            direction: SortDirection::Descending,
        });
        list.set_card_sort(sort).unwrap();

        export_lists_with_data_directory(&manager, &target, None).unwrap();
        let loaded = load_as_lists_json(&target);

        let names: Vec<&str> = loaded.get_all().iter().map(|l| l.get_name()).collect();
        assert_eq!(names, vec!["A", "B"]);
        let loaded_list = loaded.get_by_id(0).unwrap();
        let columns: Vec<(u8, &str)> = loaded_list
            .get_all_columns()
            .iter()
            .map(|column| (column.get_id(), column.get_name()))
            .collect();
        assert_eq!(
            columns,
            vec![(first_column, "First"), (second_column, "Second")]
        );
        let card = loaded_list.get_card_by_id(first_column, card_id).unwrap();
        assert_eq!(card.get_name(), "Card");
        assert_eq!(card.get_description(), "Description");
        assert_eq!(card.get_value(notes), Some(&text));
        assert_eq!(card.get_value(status), Some(&PropertyValue::Choice(0)));
        assert_eq!(
            loaded_list.get_all_properties(),
            manager.get_by_id(0).unwrap().get_all_properties()
        );
        assert_eq!(loaded_list.get_card_sort(), sort);
    }

    #[test]
    fn export_replaces_an_existing_file() {
        let temp = TempDir::new().unwrap();
        // Without an extension, to check that none is added.
        let target = temp.path().join("export");
        std::fs::write(&target, "Old content").unwrap();

        export_lists_with_data_directory(&manager_with_lists(&["New"]), &target, None).unwrap();

        let loaded = load_as_lists_json(&target);
        assert_eq!(loaded.get_by_id(0).unwrap().get_name(), "New");
        assert_eq!(std::fs::read_dir(temp.path()).unwrap().count(), 1);
    }

    #[test]
    fn failed_write_keeps_the_previous_file() {
        let temp = TempDir::new().unwrap();
        let target = temp.path().join("export.json");
        std::fs::write(&target, "Old content").unwrap();
        // A directory in the place of the temporary file makes the write fail.
        let temp_path = temp.path().join("export.json.todify-tmp");
        std::fs::create_dir(&temp_path).unwrap();

        match export_lists_with_data_directory(&manager_with_lists(&["New"]), &target, None) {
            Err(TransferError::Storage(StorageError::Io { path, .. })) => {
                assert_eq!(path, temp_path);
            }
            other => panic!("Expected Io error, got {other:?}"),
        }

        assert_eq!(read_file(&target), "Old content");
    }

    #[test]
    fn failed_rename_leaves_no_temp_file() {
        let temp = TempDir::new().unwrap();
        // A file cannot be renamed over a directory.
        let target = temp.path().join("export.json");
        std::fs::create_dir(&target).unwrap();

        match export_lists_with_data_directory(&manager_with_lists(&["A"]), &target, None) {
            Err(TransferError::Storage(StorageError::Io { path, .. })) => {
                assert_eq!(path, target);
            }
            other => panic!("Expected Io error, got {other:?}"),
        }

        assert!(!temp.path().join("export.json.todify-tmp").exists());
    }

    #[test]
    fn export_into_the_data_directory_is_rejected() {
        let temp = TempDir::new().unwrap();
        let app_directory = temp.path().join("todify");
        std::fs::create_dir(&app_directory).unwrap();
        let lists_path = app_directory.join("lists.json");
        std::fs::write(&lists_path, "Current lists").unwrap();
        // The last one is another spelling of the same directory.
        let targets = [
            lists_path.clone(),
            app_directory.join("export.json"),
            app_directory.join("..").join("todify").join("lists.json"),
        ];

        for target in targets {
            let manager = manager_with_lists(&["New"]);

            match export_lists_with_data_directory(&manager, &target, Some(temp.path())) {
                Err(TransferError::InsideDataDirectory { path }) => assert_eq!(path, target),
                other => panic!("Expected InsideDataDirectory error, got {other:?}"),
            }
        }

        assert_eq!(read_file(&lists_path), "Current lists");
        assert_eq!(std::fs::read_dir(&app_directory).unwrap().count(), 1);
    }

    #[test]
    fn export_into_a_subdirectory_of_the_data_directory_works() {
        let temp = TempDir::new().unwrap();
        let subdirectory = temp.path().join("todify").join("exports");
        std::fs::create_dir_all(&subdirectory).unwrap();
        let target = subdirectory.join("lists.json");

        let manager = manager_with_lists(&["A"]);
        export_lists_with_data_directory(&manager, &target, Some(temp.path())).unwrap();

        assert!(target.is_file());
    }

    #[test]
    fn export_works_while_a_storage_holds_the_lock() {
        let temp = TempDir::new().unwrap();
        let _storage = LocalStorage::with_data_directory(temp.path().to_path_buf()).unwrap();
        let target = temp.path().join("export.json");

        let manager = manager_with_lists(&["A"]);
        export_lists_with_data_directory(&manager, &target, Some(temp.path())).unwrap();

        assert!(target.is_file());
    }

    #[test]
    fn export_works_without_the_data_directory_and_does_not_create_it() {
        let temp = TempDir::new().unwrap();
        let target = temp.path().join("export.json");

        let manager = manager_with_lists(&["A"]);
        export_lists_with_data_directory(&manager, &target, Some(temp.path())).unwrap();

        assert!(target.is_file());
        assert!(!temp.path().join("todify").exists());
    }

    #[test]
    fn a_bare_file_name_is_in_the_current_directory() {
        let current_directory = std::env::current_dir().unwrap();

        assert!(is_directly_in(Path::new("export.json"), &current_directory));
    }
}
