// Copyright (c) 2026 naxemis
// AGPL 3.0

use crate::errors::storage_error::StorageError;
use crate::errors::transfer_error::TransferError;
use crate::helpers::local_storage::LocalStorage;
use crate::managers::list_manager::ListManager;
use dirs::data_dir;
use std::fmt;
use std::path::{Path, PathBuf};

/// Appended to the name of the export target to get the name of the temporary file.
const TEMP_SUFFIX: &str = ".todify-tmp";

/// Lists read from a file and found consistent. Only [`read_lists`] creates this, so lists
/// that were not checked cannot take its place.
#[derive(Clone)]
pub struct ImportedLists {
    list_manager: ListManager,
}

impl ImportedLists {
    /// The lists as they are in the file, with the keys and IDs that they have there.
    pub(crate) fn list_manager(&self) -> &ListManager {
        &self.list_manager
    }

    /// Like [`Self::list_manager`], but gives up the lists.
    pub(crate) fn into_list_manager(self) -> ListManager {
        self.list_manager
    }
}

/// What [`ListManager::import`] does with an imported list that has the name of a list
/// which existed before the import. Names are compared exactly. Other imported lists are
/// added under their names in both modes, even if a name repeats within the file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ImportMode {
    /// The existing lists stay. The imported list is added with ` (n)` appended to its
    /// name, where n is the first number from 2 that gives a name that no existing list,
    /// no list in the file, and no list renamed before it has.
    KeepBoth,
    /// The imported list takes the place and the ID of the existing one. Lists that share
    /// a name are paired in the order of their IDs. Imported lists left without a pair are
    /// added under the same name, and existing lists left without one stay.
    ReplaceSameName,
}

impl fmt::Debug for ImportedLists {
    /// Prints the number of lists. `ListManager` has no `Debug`, so the data is elided.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ImportedLists")
            .field("list_count", &self.list_manager.get_all().len())
            .finish_non_exhaustive()
    }
}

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

/// Reads the lists from the file at `path` and checks that they are consistent.
///
/// The file has the layout of `lists.json`, so it can be one written by [`export_lists`]
/// or a `lists.json` itself, with one list or more. As there, a file without
/// `format_version` is read as version 1.
///
/// No storage is created, no lock is taken, and nothing is written.
///
/// The file is rejected as a whole if any list in it is inconsistent. A hand-edited file
/// can hold, for example, an ID counter that is too low, so that a column or a card added
/// later would replace an existing one.
///
/// Returns [`TransferError::Storage`] if the file cannot be read, cannot be parsed, or has
/// an unsupported format version, [`TransferError::NoLists`] if it holds no list, or
/// [`TransferError::InconsistentLists`] if a list in it contradicts itself.
pub fn read_lists(path: &Path) -> Result<ImportedLists, TransferError> {
    let data = std::fs::read(path).map_err(|source| {
        TransferError::Storage(StorageError::Io {
            path: path.to_path_buf(),
            source,
        })
    })?;
    let list_manager =
        LocalStorage::parse_lists_bytes(path, &data).map_err(TransferError::Storage)?;

    if list_manager.get_all().is_empty() {
        return Err(TransferError::NoLists {
            path: path.to_path_buf(),
        });
    }
    if !list_manager.is_consistent() {
        return Err(TransferError::InconsistentLists {
            path: path.to_path_buf(),
        });
    }

    Ok(ImportedLists { list_manager })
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
    use crate::helpers::load_outcome::LoadOutcome;
    use crate::models::card_sort::{CardSort, SortDirection};
    use crate::models::property::{OptionDraft, PropertyKind};
    use crate::models::property_value::PropertyValue;
    use serde_json::{Value, json};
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

    fn write_file(path: &Path, contents: &str) {
        std::fs::write(path, contents).unwrap();
    }

    fn serialize(manager: &ListManager) -> String {
        LocalStorage::serialize_lists(manager).unwrap()
    }

    fn new_option(name: &str) -> OptionDraft {
        OptionDraft {
            id: None,
            name: name.to_owned(),
        }
    }

    /// The document of a consistent file with two lists. The first one has two columns,
    /// two cards in the first column, a text property, and a choice property with two
    /// options. All the IDs start at 0.
    fn consistent_document() -> Value {
        let mut manager = manager_with_lists(&["A", "B"]);
        let list = manager.get_mut_by_id(0).unwrap();
        let column_id = list.add_column("First").unwrap();
        list.add_column("Second").unwrap();
        list.add_card(column_id, "First").unwrap();
        list.add_card(column_id, "Second").unwrap();
        list.add_property("Notes", PropertyKind::Text, &[]).unwrap();
        let options = [new_option("Open"), new_option("Done")];
        list.add_property("Status", PropertyKind::Choice, &options)
            .unwrap();

        serde_json::from_str(&serialize(&manager)).unwrap()
    }

    /// Lists edited through the public API in the ways that move places or give out IDs.
    fn edited_manager() -> ListManager {
        let mut manager = manager_with_lists(&["Removed", "A", "B"]);
        manager.remove(0);
        let list = manager.get_mut_by_id(1).unwrap();

        let first = list.add_column("First").unwrap();
        let removed = list.add_column("Removed").unwrap();
        let last = list.add_column("Last").unwrap();
        let cards = ["A", "B", "C", "D"].map(|name| list.add_card(first, name).unwrap());
        list.add_card(removed, "Removed with its column").unwrap();
        list.remove_column(removed).unwrap();
        list.move_column_to(last, 0).unwrap();
        list.move_card_in_column(first, cards[3], 0).unwrap();
        list.remove_card(first, cards[1]).unwrap();
        let moved = list.move_card_to_column(first, cards[0], last, 0).unwrap();
        list.add_card(first, "E").unwrap();

        let notes = list.add_property("Notes", PropertyKind::Text, &[]).unwrap();
        let options = [new_option("Open"), new_option("Done")];
        let status = list
            .add_property("Status", PropertyKind::Choice, &options)
            .unwrap();
        list.set_card_value(last, moved, status, Some(PropertyValue::Choice(1)))
            .unwrap();
        // Removes the first option, moves the second one, and adds a new one.
        let kept = OptionDraft {
            id: Some(1),
            name: String::from("Done"),
        };
        list.update_property(status, "Status", &[new_option("Blocked"), kept])
            .unwrap();
        list.remove_property(notes).unwrap();
        list.set_card_sort(Some(CardSort {
            property_id: status,
            direction: SortDirection::Ascending,
        }))
        .unwrap();

        manager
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

    #[test]
    fn lists_edited_through_the_public_api_are_consistent() {
        assert!(edited_manager().is_consistent());
    }

    #[test]
    fn exported_lists_are_read_back_unchanged() {
        let temp = TempDir::new().unwrap();
        let target = temp.path().join("export.json");
        let manager = edited_manager();

        export_lists_with_data_directory(&manager, &target, None).unwrap();
        let imported = read_lists(&target).unwrap();

        assert_eq!(serialize(&imported.list_manager), serialize(&manager));
    }

    #[test]
    fn debug_of_imported_lists_prints_only_their_number() {
        let temp = TempDir::new().unwrap();
        let file = temp.path().join("lists.json");
        write_file(&file, &serialize(&manager_with_lists(&["A", "B"])));

        let imported = read_lists(&file).unwrap();

        assert_eq!(
            format!("{imported:?}"),
            "ImportedLists { list_count: 2, .. }"
        );
    }

    #[test]
    fn a_file_from_an_older_version_is_accepted() {
        let temp = TempDir::new().unwrap();
        let file = temp.path().join("lists.json");
        // No `format_version`, properties, or sorting.
        write_file(
            &file,
            concat!(
                r#"{"lists":{"0":{"id":0,"name":"A","column_manager":"#,
                r#"{"columns":{"0":{"id":0,"name":"Column","column_place":0,"card_manager":"#,
                r#"{"cards":{"0":{"id":0,"name":"Card","description":"Text","card_place":0}},"#,
                r#""next_id":1}}},"next_id":1}}},"next_id":1}"#,
            ),
        );

        let imported = read_lists(&file).unwrap();

        let list = imported.list_manager.get_by_id(0).unwrap();
        assert_eq!(list.get_card_by_id(0, 0).unwrap().get_description(), "Text");
    }

    #[test]
    fn data_that_the_application_tolerates_is_accepted() {
        let temp = TempDir::new().unwrap();
        let file = temp.path().join("lists.json");
        // The list is under another ID than its own, and `next_id` of the lists is too
        // low. Property 0 has no option 5, and there is no property 7 for the value and
        // the sorting.
        write_file(
            &file,
            concat!(
                r#"{"format_version":1,"lists":{"3":{"id":5,"name":"A","column_manager":"#,
                r#"{"columns":{"0":{"id":0,"name":"Column","column_place":0,"card_manager":"#,
                r#"{"cards":{"0":{"id":0,"name":"Card","description":"","card_place":0,"#,
                r#""values":{"0":{"Choice":5},"7":{"Text":"A"}}}},"next_id":1}}},"next_id":1},"#,
                r#""property_manager":{"properties":{"0":{"id":0,"name":"Status","#,
                r#""kind":"Choice","options":[{"id":0,"name":"Open"}],"next_option_id":1}},"#,
                r#""next_id":1},"#,
                r#""card_sort":{"property_id":7,"direction":"Ascending"}}},"next_id":0}"#,
            ),
        );

        let result = read_lists(&file);

        assert!(result.is_ok(), "{result:?}");
    }

    #[test]
    fn any_single_inconsistency_rejects_the_whole_file() {
        const LIST: &str = "/lists/0";
        const COLUMNS: &str = "/lists/0/column_manager";
        const CARDS: &str = "/lists/0/column_manager/columns/0/card_manager";
        const PROPERTIES: &str = "/lists/0/property_manager";
        const CHOICE: &str = "/lists/0/property_manager/properties/1";
        // Where to change the consistent document, and the new value.
        let cases = [
            // Keys that differ from the IDs.
            (COLUMNS, "/columns/0/id", json!(1)),
            (CARDS, "/cards/0/id", json!(1)),
            (PROPERTIES, "/properties/0/id", json!(1)),
            // ID counters that would give out a used ID again.
            (COLUMNS, "/next_id", json!(1)),
            (CARDS, "/next_id", json!(1)),
            (PROPERTIES, "/next_id", json!(1)),
            (CHOICE, "/next_option_id", json!(1)),
            // Repeated places and gaps between them.
            (COLUMNS, "/columns/1/column_place", json!(0)),
            (COLUMNS, "/columns/1/column_place", json!(2)),
            (CARDS, "/cards/1/card_place", json!(0)),
            (CARDS, "/cards/1/card_place", json!(2)),
            // Empty names.
            (LIST, "/name", json!("  ")),
            ("/lists/1", "/name", json!("  ")),
            (COLUMNS, "/columns/1/name", json!("  ")),
            (CARDS, "/cards/1/name", json!("  ")),
            (PROPERTIES, "/properties/0/name", json!("  ")),
            (CHOICE, "/options/1/name", json!("  ")),
            // Options.
            (CHOICE, "/options/1/id", json!(0)),
            (CHOICE, "/options", json!([])),
            (CHOICE, "/kind", json!("Text")),
        ];
        let temp = TempDir::new().unwrap();
        let file = temp.path().join("lists.json");
        let consistent = consistent_document();
        write_file(&file, &consistent.to_string());
        assert!(read_lists(&file).is_ok());

        for (object, field, value) in cases {
            let pointer = format!("{object}{field}");
            let mut document = consistent.clone();
            *document.pointer_mut(&pointer).unwrap() = value.clone();
            write_file(&file, &document.to_string());

            match read_lists(&file) {
                Err(TransferError::InconsistentLists { path }) => assert_eq!(path, file),
                other => panic!("Expected InconsistentLists for {pointer} {value}, got {other:?}"),
            }
        }
    }

    #[test]
    fn a_file_without_the_list_format_is_not_read() {
        let temp = TempDir::new().unwrap();
        let file = temp.path().join("lists.json");

        for content in ["Invalid JSON", "[]", "{}", r#"{"name":"A"}"#] {
            write_file(&file, content);

            match read_lists(&file) {
                Err(TransferError::Storage(StorageError::Deserialization { path, .. })) => {
                    assert_eq!(path, file);
                }
                other => panic!("Expected Deserialization error for {content}, got {other:?}"),
            }
        }
    }

    #[test]
    fn a_file_with_an_unsupported_version_is_not_read() {
        let temp = TempDir::new().unwrap();
        let file = temp.path().join("lists.json");
        write_file(&file, r#"{"format_version":2,"lists":{},"next_id":0}"#);

        match read_lists(&file) {
            Err(TransferError::Storage(StorageError::UnsupportedFormatVersion {
                path,
                version_found,
            })) => {
                assert_eq!(path, file);
                assert_eq!(version_found, 2);
            }
            other => panic!("Expected UnsupportedFormatVersion error, got {other:?}"),
        }
    }

    #[test]
    fn a_missing_file_is_an_io_error() {
        let temp = TempDir::new().unwrap();
        let file = temp.path().join("missing.json");

        match read_lists(&file) {
            Err(TransferError::Storage(StorageError::Io { path, source })) => {
                assert_eq!(path, file);
                assert_eq!(source.kind(), std::io::ErrorKind::NotFound);
            }
            other => panic!("Expected Io error, got {other:?}"),
        }
    }

    #[test]
    fn a_file_without_lists_is_rejected() {
        let temp = TempDir::new().unwrap();
        let file = temp.path().join("lists.json");
        write_file(&file, &serialize(&ListManager::new()));

        match read_lists(&file) {
            Err(TransferError::NoLists { path }) => assert_eq!(path, file),
            other => panic!("Expected NoLists error, got {other:?}"),
        }
    }

    #[test]
    fn reading_changes_nothing() {
        let temp = TempDir::new().unwrap();
        let file = temp.path().join("lists.json");

        // One file that is accepted and one that is not.
        for content in [serialize(&manager_with_lists(&["A"])), String::from("[]")] {
            write_file(&file, &content);

            let _ = read_lists(&file);

            assert_eq!(read_file(&file), content);
            assert_eq!(std::fs::read_dir(temp.path()).unwrap().count(), 1);
        }
    }

    #[test]
    fn the_lists_json_of_a_running_storage_can_be_read() {
        let temp = TempDir::new().unwrap();
        let storage = LocalStorage::with_data_directory(temp.path().to_path_buf()).unwrap();
        storage.save_lists(&manager_with_lists(&["A"])).unwrap();

        let imported = read_lists(&temp.path().join("todify").join("lists.json")).unwrap();

        assert_eq!(imported.list_manager.get_by_id(0).unwrap().get_name(), "A");
    }
}
