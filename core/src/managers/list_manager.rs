// Copyright (c) 2026 naxemis
// AGPL 3.0

use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet, VecDeque};

use crate::errors::list_error::ListError;
use crate::errors::transfer_error::TransferError;
use crate::helpers::list_transfer::{ImportMode, ImportedLists};
use crate::models::list::List;

/// Stores and manages the lists in the application.
#[derive(Serialize, Deserialize, Clone)]
pub struct ListManager {
    lists: BTreeMap<u16, List>,
    next_id: u32,
}

impl ListManager {
    /// Creates an empty list manager.
    pub fn new() -> Self {
        Self {
            lists: BTreeMap::new(),
            next_id: 0,
        }
    }

    /// Adds a list and returns its generated ID.
    ///
    /// Leading and trailing whitespace is removed from `name`.
    ///
    /// Returns [`ListError::ListIdLimitReached`] when no more list IDs are available.
    pub fn add(&mut self, name: &str) -> Result<u16, ListError> {
        if self.next_id > u32::from(u16::MAX) {
            return Err(ListError::ListIdLimitReached);
        }

        let list_name = name.trim().to_string();
        if list_name.is_empty() {
            return Err(ListError::EmptyName);
        }

        let list_id = self.next_id as u16;
        let list = List::new(list_id, list_name);
        self.lists.insert(list_id, list);
        self.next_id += 1;
        Ok(list_id)
    }

    /// Removes the list with the given ID.
    ///
    /// Returns the removed list, or `None` if no list has that ID.
    pub fn remove(&mut self, id: u16) -> Option<List> {
        self.lists.remove(&id)
    }

    /// Finds a list by its ID.
    ///
    /// Returns `None` if no list has the given ID.
    pub fn get_by_id(&self, id: u16) -> Option<&List> {
        self.lists.get(&id)
    }

    /// Finds a list by its ID and returns its mutable version.
    ///
    /// Returns `None` if no list has the given ID.
    pub fn get_mut_by_id(&mut self, id: u16) -> Option<&mut List> {
        self.lists.get_mut(&id)
    }

    /// Finds all lists whose names exactly match `name`.
    pub fn get_by_name(&self, name: &str) -> Vec<&List> {
        let mut matching_lists = Vec::new();

        for list in self.lists.values() {
            if list.get_name() == name {
                matching_lists.push(list);
            }
        }

        matching_lists
    }

    /// Returns all lists, ordered by ID.
    pub fn get_all(&self) -> Vec<&List> {
        self.lists.values().collect()
    }

    /// Returns a copy of the manager that holds only the list with the given ID.
    ///
    /// The list keeps its ID, and the next list added to the copy gets the ID after it.
    ///
    /// Returns `None` if no list has the given ID.
    pub fn with_only(&self, id: u16) -> Option<Self> {
        let list = self.lists.get(&id)?.clone();

        Some(Self {
            lists: BTreeMap::from([(id, list)]),
            next_id: u32::from(id) + 1,
        })
    }

    /// Renames the list with the given ID.
    ///
    /// Leading and trailing whitespace is removed from `new_name`.
    ///
    /// Returns [`ListError::EmptyName`] if the trimmed name is empty, or
    /// [`ListError::ListNotFound`] if no list has the given ID.
    pub fn rename(&mut self, id: u16, new_name: &str) -> Result<(), ListError> {
        let name = new_name.trim();
        if name.is_empty() {
            return Err(ListError::EmptyName);
        }

        match self.lists.get_mut(&id) {
            Some(list) => {
                list.rename(name);
                Ok(())
            }
            None => Err(ListError::ListNotFound),
        }
    }

    /// Returns the names of imported lists that at least one list of this manager has.
    /// Names are compared exactly.
    ///
    /// Each name is returned once, in the order of the file. A name that repeats only
    /// within the file is not a conflict.
    pub fn import_conflicts<'a>(&self, imported: &'a ImportedLists) -> Vec<&'a str> {
        let existing_names = self.names();
        let mut returned_names = BTreeSet::new();

        imported
            .list_manager()
            .lists
            .values()
            .map(List::get_name)
            // `insert` is `false` for a name that is already in the set.
            .filter(|name| existing_names.contains(name) && returned_names.insert(*name))
            .collect()
    }

    /// Adds the imported lists. `mode` decides what happens to those that have the name of
    /// a list of this manager, as [`ImportMode`] describes.
    ///
    /// New lists get IDs from this manager, in the order of the file, so the IDs in the
    /// file do not matter. The content of the lists, including the IDs within them, does
    /// not change.
    ///
    /// Returns [`TransferError::ListIdLimitReached`] if there are not enough list IDs for
    /// all the new lists. Nothing changes then.
    pub fn import(
        &mut self,
        imported: ImportedLists,
        mode: ImportMode,
    ) -> Result<(), TransferError> {
        let mut lists: Vec<List> = imported.into_list_manager().lists.into_values().collect();
        let replaced_ids = match mode {
            ImportMode::KeepBoth => {
                self.rename_conflicting(&mut lists);
                vec![None; lists.len()]
            }
            ImportMode::ReplaceSameName => self.paired_ids(&lists),
        };

        self.insert_imported(lists, replaced_ids)
    }

    /// The names of all lists.
    fn names(&self) -> BTreeSet<&str> {
        self.lists.values().map(List::get_name).collect()
    }

    /// Renames those of the imported `lists` that have the name of a list of this manager,
    /// as [`ImportMode::KeepBoth`] describes.
    fn rename_conflicting(&self, lists: &mut [List]) {
        let existing_names = self.names();
        // Owned, because the lists change while the set is in use.
        let mut taken_names: BTreeSet<String> = existing_names
            .iter()
            .copied()
            .chain(lists.iter().map(List::get_name))
            .map(str::to_owned)
            .collect();

        for list in lists {
            if !existing_names.contains(list.get_name()) {
                continue;
            }

            let new_name = first_free_name(list.get_name(), &taken_names);
            list.rename(&new_name);
            taken_names.insert(new_name);
        }
    }

    /// For each of the imported `lists`, the ID of the list of this manager that it
    /// replaces, or `None` if it replaces none.
    ///
    /// Lists that share a name are paired in order: `lists` are in the order of the file,
    /// and the IDs of this manager are taken from the lowest.
    fn paired_ids(&self, lists: &[List]) -> Vec<Option<u16>> {
        let mut unpaired_ids: BTreeMap<&str, VecDeque<u16>> = BTreeMap::new();
        for (&id, list) in &self.lists {
            unpaired_ids
                .entry(list.get_name())
                .or_default()
                .push_back(id);
        }

        lists
            .iter()
            .map(|list| {
                unpaired_ids
                    .get_mut(list.get_name())
                    .and_then(VecDeque::pop_front)
            })
            .collect()
    }

    /// Puts each of `lists` in the place of the list that `replaced_ids` names at the same
    /// position, or adds it under a new ID where that is `None`.
    ///
    /// Returns [`TransferError::ListIdLimitReached`] without changing anything if there
    /// are not enough IDs for all the new lists.
    fn insert_imported(
        &mut self,
        lists: Vec<List>,
        replaced_ids: Vec<Option<u16>>,
    ) -> Result<(), TransferError> {
        let new_count = replaced_ids.iter().filter(|id| id.is_none()).count();
        // All the new IDs are chosen before anything changes.
        let new_ids: Vec<u16> = match u16::try_from(self.first_unused_id()) {
            Ok(first_id) => (first_id..=u16::MAX).take(new_count).collect(),
            Err(_) => Vec::new(),
        };
        if new_ids.len() < new_count {
            return Err(TransferError::ListIdLimitReached);
        }

        if let Some(&last_id) = new_ids.last() {
            self.next_id = u32::from(last_id) + 1;
        }

        let mut new_ids = new_ids.into_iter();
        for (mut list, replaced_id) in lists.into_iter().zip(replaced_ids) {
            let id = replaced_id
                .or_else(|| new_ids.next())
                .expect("there is a new ID for every list that replaces none");
            list.change_id(id);
            self.lists.insert(id, list);
        }

        Ok(())
    }

    /// The first ID that a new list can get without overwriting one. Above `u16::MAX` if
    /// no ID is left.
    ///
    /// This is `next_id`, unless a hand-edited file made that too low.
    fn first_unused_id(&self) -> u32 {
        let after_last_list = self
            .lists
            .last_key_value()
            .map_or(0, |(&id, _)| u32::from(id) + 1);

        self.next_id.max(after_last_list)
    }

    /// Whether every list is consistent, as [`List::is_consistent`] describes.
    ///
    /// The keys, the IDs, and `next_id` of the lists themselves are not checked, because an
    /// import gives the lists new IDs.
    pub(crate) fn is_consistent(&self) -> bool {
        self.lists.values().all(List::is_consistent)
    }
}

impl Default for ListManager {
    fn default() -> Self {
        Self::new()
    }
}

/// `name` with ` (n)` appended, where n is the first number from 2 that gives a name that
/// is not in `taken_names`.
fn first_free_name(name: &str, taken_names: &BTreeSet<String>) -> String {
    (2u32..)
        .map(|number| format!("{name} ({number})"))
        .find(|candidate| !taken_names.contains(candidate))
        .expect("there are far fewer names than numbers")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::helpers::list_transfer::read_lists;
    use crate::models::card_sort::{CardSort, SortDirection};
    use crate::models::property::{OptionDraft, PropertyKind};
    use crate::models::property_value::PropertyValue;
    use tempfile::TempDir;

    const BOTH_MODES: [ImportMode; 2] = [ImportMode::KeepBoth, ImportMode::ReplaceSameName];

    fn manager_with_lists(names: &[&str]) -> ListManager {
        let mut manager = ListManager::new();

        for name in names {
            manager.add(name).unwrap();
        }

        manager
    }

    /// Lists with the given names, each with one column with the given mark as its name,
    /// which tells apart lists that share a name.
    fn manager_with_marked_lists(lists: &[(&str, &str)]) -> ListManager {
        let mut manager = ListManager::new();

        for (name, mark) in lists {
            let id = manager.add(name).unwrap();
            manager.get_mut_by_id(id).unwrap().add_column(mark).unwrap();
        }

        manager
    }

    /// The ID, name, and mark of every list made by [`manager_with_marked_lists`].
    fn marked_lists(manager: &ListManager) -> Vec<(u16, &str, &str)> {
        manager
            .get_all()
            .into_iter()
            .map(|list| {
                let mark = list.get_all_columns()[0].get_name();
                (list.get_id(), list.get_name(), mark)
            })
            .collect()
    }

    fn ids_and_names(manager: &ListManager) -> Vec<(u16, &str)> {
        manager
            .get_all()
            .into_iter()
            .map(|list| (list.get_id(), list.get_name()))
            .collect()
    }

    fn serialize(manager: &ListManager) -> String {
        serde_json::to_string(manager).unwrap()
    }

    /// The lists of `manager`, written to a file and read from it, as an import gets them.
    fn imported(manager: &ListManager) -> ImportedLists {
        let temp = TempDir::new().unwrap();
        let file = temp.path().join("lists.json");
        std::fs::write(&file, serialize(manager)).unwrap();

        read_lists(&file).unwrap()
    }

    #[test]
    fn add() {
        let mut manager = ListManager::new();

        let result = manager.add("A");

        assert_eq!(result, Ok(0));
    }

    #[test]
    fn add_empty_name() {
        let mut manager = ListManager::new();

        let result = manager.add("");

        assert_eq!(result, Err(ListError::EmptyName));
    }

    #[test]
    fn get_by_id() {
        let mut manager = ListManager::new();

        let result = manager.add("A");

        assert!(manager.get_by_id(result.unwrap()).is_some());
    }

    #[test]
    fn get_by_id_missing() {
        let manager = ListManager::new();

        assert!(manager.get_by_id(0).is_none());
    }

    #[test]
    fn get_mut_by_id() {
        let mut manager = ListManager::new();

        let id_a = manager.add("A").unwrap();
        let id_b = manager.add("B").unwrap();

        let list_a = manager.get_mut_by_id(id_a).unwrap();
        let column_id = list_a.add_column("A").unwrap();

        let list_a = manager.get_by_id(id_a).unwrap();
        let result_a = list_a.get_column_by_id(column_id);

        let list_b = manager.get_by_id(id_b).unwrap();
        let result_b = list_b.get_column_by_id(column_id);

        assert!(result_a.is_some());
        assert!(result_b.is_none());
    }

    #[test]
    fn get_mut_by_id_missing() {
        let mut manager = ListManager::new();

        assert!(manager.get_mut_by_id(0).is_none());
    }

    #[test]
    fn get_by_name() {
        let mut manager = ListManager::new();
        manager.add("A").unwrap();

        let result = manager.get_by_name("A");

        assert!(!result.is_empty());
    }

    #[test]
    fn get_by_name_missing() {
        let manager = ListManager::new();

        assert!(manager.get_by_name("A").is_empty());
    }

    #[test]
    fn get_all_empty() {
        let manager = ListManager::new();

        assert!(manager.get_all().is_empty());
    }

    #[test]
    fn get_all_after_removing_middle_list() {
        let mut manager = ListManager::new();
        let id_a = manager.add("A").unwrap();
        let id_b = manager.add("B").unwrap();
        let id_c = manager.add("C").unwrap();
        manager.remove(id_b);

        let result: Vec<u16> = manager.get_all().iter().map(|list| list.get_id()).collect();

        assert_eq!(result, vec![id_a, id_c]);
    }

    #[test]
    fn remove() {
        let mut manager = ListManager::new();
        let id = manager.add("A").unwrap();

        let result = manager.remove(id);

        assert!(result.is_some());
        assert!(manager.get_by_id(id).is_none());
    }

    #[test]
    fn remove_missing() {
        let mut manager = ListManager::new();

        let result = manager.remove(0);

        assert!(result.is_none());
    }

    #[test]
    fn with_only_keeps_only_the_given_list() {
        let mut manager = ListManager::new();
        manager.add("A").unwrap();
        let id_b = manager.add("B").unwrap();
        manager.add("C").unwrap();

        let result = manager.with_only(id_b).unwrap();

        let lists: Vec<(u16, &str)> = result
            .get_all()
            .iter()
            .map(|list| (list.get_id(), list.get_name()))
            .collect();
        assert_eq!(lists, vec![(id_b, "B")]);
        assert_eq!(manager.get_all().len(), 3);
    }

    #[test]
    fn with_only_missing() {
        let mut manager = ListManager::new();
        let id = manager.add("A").unwrap();

        assert!(manager.with_only(id + 1).is_none());
    }

    #[test]
    fn add_after_with_only_does_not_overwrite_the_list() {
        let mut manager = ListManager::new();
        manager.add("A").unwrap();
        let id_b = manager.add("B").unwrap();
        let mut result = manager.with_only(id_b).unwrap();

        let added = result.add("C");

        assert_eq!(added, Ok(id_b + 1));
        assert_eq!(result.get_by_id(id_b).unwrap().get_name(), "B");
        assert_eq!(result.get_all().len(), 2);
    }

    #[test]
    fn rename() {
        let mut manager = ListManager::new();
        let id = manager.add("A").unwrap();
        manager.rename(id, "B").unwrap();

        let result = manager.get_by_id(id).unwrap();

        assert_eq!(result.get_name(), "B");
    }

    #[test]
    fn rename_missing() {
        let mut manager = ListManager::new();
        let id = 0;

        let result = manager.rename(id, "B");

        assert_eq!(manager.lists.len(), 0);
        assert_eq!(result, Err(ListError::ListNotFound));
    }

    #[test]
    fn rename_empty_name() {
        let mut manager = ListManager::new();
        let id = manager.add("A").unwrap();

        let result = manager.rename(id, "  ");

        assert_eq!(result, Err(ListError::EmptyName));
    }

    #[test]
    fn import_conflicts_without_a_shared_name() {
        let manager = manager_with_lists(&["A"]);
        // Names are compared exactly, so the case matters.
        let imported = imported(&manager_with_lists(&["a", "B"]));

        assert!(manager.import_conflicts(&imported).is_empty());
        assert!(ListManager::new().import_conflicts(&imported).is_empty());
    }

    #[test]
    fn import_conflicts_are_in_the_order_of_the_file() {
        let manager = manager_with_lists(&["A", "B", "C"]);
        let imported = imported(&manager_with_lists(&["C", "X", "A"]));

        let result = manager.import_conflicts(&imported);

        assert_eq!(result, vec!["C", "A"]);
    }

    #[test]
    fn a_name_repeated_only_in_the_file_is_not_a_conflict() {
        let manager = manager_with_lists(&["B"]);
        let imported = imported(&manager_with_lists(&["A", "A"]));

        assert!(manager.import_conflicts(&imported).is_empty());
    }

    #[test]
    fn a_repeated_conflicting_name_is_returned_once() {
        let manager = manager_with_lists(&["A", "A"]);
        let imported = imported(&manager_with_lists(&["A", "B", "A"]));

        let result = manager.import_conflicts(&imported);

        assert_eq!(result, vec!["A"]);
    }

    #[test]
    fn import_into_an_empty_manager_keeps_the_names() {
        let source = manager_with_lists(&["A", "B", "A"]);

        for mode in BOTH_MODES {
            let mut manager = ListManager::new();

            manager.import(imported(&source), mode).unwrap();

            assert_eq!(
                ids_and_names(&manager),
                vec![(0, "A"), (1, "B"), (2, "A")],
                "{mode:?}"
            );
        }
    }

    #[test]
    fn import_without_conflicts_keeps_the_names() {
        let source = manager_with_lists(&["A", "A"]);

        for mode in BOTH_MODES {
            let mut manager = manager_with_lists(&["X"]);

            manager.import(imported(&source), mode).unwrap();

            assert_eq!(
                ids_and_names(&manager),
                vec![(0, "X"), (1, "A"), (2, "A")],
                "{mode:?}"
            );
        }
    }

    #[test]
    fn keep_both_appends_a_number_to_the_imported_list() {
        let mut manager = manager_with_marked_lists(&[("A", "Old")]);
        let source = manager_with_marked_lists(&[("A", "New")]);

        manager
            .import(imported(&source), ImportMode::KeepBoth)
            .unwrap();

        assert_eq!(
            marked_lists(&manager),
            vec![(0, "A", "Old"), (1, "A (2)", "New")]
        );
    }

    #[test]
    fn keep_both_skips_taken_names() {
        // The existing lists, the lists in the file, and the names after the import.
        let cases: [(&[&str], &[&str], &[&str]); 2] = [
            // Taken by an existing list.
            (&["A", "A (2)"], &["A"], &["A", "A (2)", "A (3)"]),
            // Taken by a list in the file, which comes after the renamed one.
            (&["A"], &["A", "A (2)"], &["A", "A (3)", "A (2)"]),
        ];

        for (existing, in_file, expected) in cases {
            let mut manager = manager_with_lists(existing);
            let source = manager_with_lists(in_file);

            manager
                .import(imported(&source), ImportMode::KeepBoth)
                .unwrap();

            let names: Vec<&str> = manager.get_all().iter().map(|l| l.get_name()).collect();
            assert_eq!(names, expected);
        }
    }

    #[test]
    fn keep_both_gives_repeated_names_different_numbers() {
        let mut manager = manager_with_lists(&["A"]);
        let source = manager_with_lists(&["A", "A"]);

        manager
            .import(imported(&source), ImportMode::KeepBoth)
            .unwrap();

        assert_eq!(
            ids_and_names(&manager),
            vec![(0, "A"), (1, "A (2)"), (2, "A (3)")]
        );
    }

    #[test]
    fn replace_keeps_the_id_and_takes_the_new_content() {
        let mut manager = manager_with_marked_lists(&[("X", "x"), ("A", "Old"), ("Y", "y")]);
        let source = manager_with_marked_lists(&[("A", "New")]);

        manager
            .import(imported(&source), ImportMode::ReplaceSameName)
            .unwrap();

        assert_eq!(
            marked_lists(&manager),
            vec![(0, "X", "x"), (1, "A", "New"), (2, "Y", "y")]
        );
        assert_eq!(manager.add("Z"), Ok(3));
    }

    #[test]
    fn replace_adds_the_imported_lists_without_a_pair() {
        let mut manager = manager_with_marked_lists(&[("A", "Old 1"), ("B", "b"), ("A", "Old 2")]);
        let source = manager_with_marked_lists(&[
            ("A", "New 1"),
            ("C", "c"),
            ("A", "New 2"),
            ("A", "New 3"),
        ]);

        manager
            .import(imported(&source), ImportMode::ReplaceSameName)
            .unwrap();

        assert_eq!(
            marked_lists(&manager),
            vec![
                (0, "A", "New 1"),
                (1, "B", "b"),
                (2, "A", "New 2"),
                (3, "C", "c"),
                (4, "A", "New 3"),
            ]
        );
    }

    #[test]
    fn replace_leaves_the_existing_lists_without_a_pair() {
        let mut manager =
            manager_with_marked_lists(&[("A", "Old 1"), ("A", "Old 2"), ("A", "Old 3")]);
        let source = manager_with_marked_lists(&[("A", "New 1"), ("A", "New 2")]);

        manager
            .import(imported(&source), ImportMode::ReplaceSameName)
            .unwrap();

        assert_eq!(
            marked_lists(&manager),
            vec![(0, "A", "New 1"), (1, "A", "New 2"), (2, "A", "Old 3")]
        );
    }

    #[test]
    fn an_import_without_enough_ids_changes_nothing() {
        // `next_id`, the mode, and the lists in the file. The existing list is `A`.
        let cases: [(u32, ImportMode, &[&str]); 4] = [
            // One ID is left for two new lists.
            (u32::from(u16::MAX), ImportMode::KeepBoth, &["A", "B"]),
            (
                u32::from(u16::MAX),
                ImportMode::ReplaceSameName,
                &["A", "B", "C"],
            ),
            // No ID is left.
            (u32::from(u16::MAX) + 1, ImportMode::KeepBoth, &["B"]),
            (u32::MAX, ImportMode::ReplaceSameName, &["B"]),
        ];

        for (next_id, mode, in_file) in cases {
            let mut manager = manager_with_marked_lists(&[("A", "Old")]);
            manager.next_id = next_id;
            let before = serialize(&manager);

            let result = manager.import(imported(&manager_with_lists(in_file)), mode);

            assert!(
                matches!(result, Err(TransferError::ListIdLimitReached)),
                "{result:?}"
            );
            assert_eq!(serialize(&manager), before);
        }
    }

    #[test]
    fn an_import_can_use_the_last_ids() {
        for mode in BOTH_MODES {
            let mut manager = manager_with_lists(&["A"]);
            manager.next_id = u32::from(u16::MAX) - 1;

            manager
                .import(imported(&manager_with_lists(&["B", "C"])), mode)
                .unwrap();

            assert_eq!(
                ids_and_names(&manager),
                vec![(0, "A"), (u16::MAX - 1, "B"), (u16::MAX, "C")]
            );
            assert_eq!(manager.add("D"), Err(ListError::ListIdLimitReached));
        }
    }

    #[test]
    fn replace_needs_no_free_id_without_new_lists() {
        let mut manager = manager_with_marked_lists(&[("A", "Old")]);
        manager.next_id = u32::from(u16::MAX) + 1;
        let source = manager_with_marked_lists(&[("A", "New")]);

        manager
            .import(imported(&source), ImportMode::ReplaceSameName)
            .unwrap();

        assert_eq!(marked_lists(&manager), vec![(0, "A", "New")]);
    }

    #[test]
    fn an_import_does_not_overwrite_a_list_above_next_id() {
        let mut manager = manager_with_lists(&["A", "B"]);
        // Too low, as only a hand-edited file can have it.
        manager.next_id = 0;

        manager
            .import(imported(&manager_with_lists(&["C"])), ImportMode::KeepBoth)
            .unwrap();

        assert_eq!(ids_and_names(&manager), vec![(0, "A"), (1, "B"), (2, "C")]);
    }

    #[test]
    fn the_ids_in_the_file_do_not_matter() {
        // The list is under the key 40, and its own ID is 7.
        let mut source = manager_with_lists(&["B"]);
        let mut list = source.lists.remove(&0).unwrap();
        list.change_id(7);
        source.lists.insert(40, list);

        for (mode, existing, id) in [
            (ImportMode::KeepBoth, "A", 1),
            (ImportMode::ReplaceSameName, "B", 0),
        ] {
            let mut manager = manager_with_lists(&[existing]);

            manager.import(imported(&source), mode).unwrap();

            assert_eq!(manager.get_by_id(id).unwrap().get_id(), id);
            assert!(manager.get_by_id(7).is_none());
            assert!(manager.get_by_id(40).is_none());
        }
    }

    /// A list `A` with a column, a card with a value, and a choice property that the cards
    /// are sorted by. A column and a property were removed, so the ID counters within the
    /// list are ahead of what it holds.
    fn manager_with_content() -> ListManager {
        let mut manager = manager_with_lists(&["A"]);
        let list = manager.get_mut_by_id(0).unwrap();

        let removed_column = list.add_column("Removed").unwrap();
        list.remove_column(removed_column).unwrap();
        let column_id = list.add_column("Column").unwrap();
        let card_id = list.add_card(column_id, "Card").unwrap();

        let removed_property = list.add_property("Notes", PropertyKind::Text, &[]).unwrap();
        list.remove_property(removed_property).unwrap();
        let option = OptionDraft {
            id: None,
            name: String::from("Open"),
        };
        let status = list
            .add_property("Status", PropertyKind::Choice, &[option])
            .unwrap();
        list.set_card_value(column_id, card_id, status, Some(PropertyValue::Choice(0)))
            .unwrap();
        list.set_card_sort(Some(CardSort {
            property_id: status,
            direction: SortDirection::Descending,
        }))
        .unwrap();

        manager
    }

    #[test]
    fn an_import_keeps_the_content_of_a_list() {
        let source = manager_with_content();

        for (mode, existing) in [
            (ImportMode::KeepBoth, "B"),
            (ImportMode::ReplaceSameName, "A"),
        ] {
            let mut manager = manager_with_lists(&["X", existing]);

            manager.import(imported(&source), mode).unwrap();

            let list = manager.get_by_name("A")[0];
            let mut expected = source.get_by_id(0).unwrap().clone();
            expected.change_id(list.get_id());
            // Compares everything that is saved, including the ID counters.
            assert_eq!(
                serde_json::to_value(list).unwrap(),
                serde_json::to_value(&expected).unwrap()
            );
        }
    }

    #[test]
    fn an_imported_list_can_be_extended_without_losing_content() {
        let mut manager = manager_with_lists(&["X"]);
        manager
            .import(imported(&manager_with_content()), ImportMode::KeepBoth)
            .unwrap();

        let list = manager.get_mut_by_id(1).unwrap();
        let column_id = list.get_all_columns()[0].get_id();
        list.add_column("New").unwrap();
        list.add_card(column_id, "New").unwrap();
        list.add_property("New", PropertyKind::Text, &[]).unwrap();
        manager.add("New").unwrap();

        assert_eq!(
            ids_and_names(&manager),
            vec![(0, "X"), (1, "A"), (2, "New")]
        );
        let list = manager.get_by_id(1).unwrap();
        assert_eq!(list.get_all_columns().len(), 2);
        let column = list.get_column_by_id(column_id).unwrap();
        assert_eq!(column.get_all_cards().len(), 2);
        assert_eq!(list.get_all_properties().len(), 2);
    }
}
