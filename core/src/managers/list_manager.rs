// Copyright (c) 2026 naxemis
// AGPL 3.0

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

use crate::errors::list_error::ListError;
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

#[cfg(test)]
mod tests {
    use super::*;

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
}
