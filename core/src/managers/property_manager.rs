// Copyright (c) 2026 naxemis
// AGPL 3.0

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

use crate::errors::property_error::PropertyError;
use crate::models::property::{OptionDraft, Property, PropertyKind};
use crate::models::property_value::PropertyValue;

/// Stores and manages the property definitions of a single list.
#[derive(Serialize, Deserialize, Clone)]
pub(crate) struct PropertyManager {
    properties: BTreeMap<u16, Property>,
    next_id: u32,
}

impl PropertyManager {
    /// Creates an empty property manager.
    pub(crate) fn new() -> Self {
        Self {
            properties: BTreeMap::new(),
            next_id: 0,
        }
    }

    /// Returns whether no property was ever added. Such a manager is not saved.
    ///
    /// A manager whose properties were all removed still has to be saved, so that their
    /// IDs are not given out again.
    pub(crate) fn is_unused(&self) -> bool {
        self.properties.is_empty() && self.next_id == 0
    }

    /// Adds a property and returns its generated ID.
    pub(crate) fn add(
        &mut self,
        name: &str,
        kind: PropertyKind,
        drafts: &[OptionDraft],
    ) -> Result<u16, PropertyError> {
        let id = u16::try_from(self.next_id).map_err(|_| PropertyError::PropertyIdLimitReached)?;
        let property = Property::new(id, name, kind, drafts)?;

        self.properties.insert(id, property);
        self.next_id += 1;

        Ok(id)
    }

    /// Replaces the name and the options of the property with the given ID.
    pub(crate) fn update(
        &mut self,
        id: u16,
        name: &str,
        drafts: &[OptionDraft],
    ) -> Result<(), PropertyError> {
        self.properties
            .get_mut(&id)
            .ok_or(PropertyError::PropertyNotFound)?
            .update(name, drafts)
    }

    /// Removes the property with the given ID.
    ///
    /// Returns the removed property, or `None` if no property has that ID.
    pub(crate) fn remove(&mut self, id: u16) -> Option<Property> {
        self.properties.remove(&id)
    }

    /// Finds a property by its ID.
    pub(crate) fn get_by_id(&self, id: u16) -> Option<&Property> {
        self.properties.get(&id)
    }

    /// Checks that a card may get `value` for the property with the given ID. No value
    /// fits every property that exists.
    pub(crate) fn check_value(
        &self,
        id: u16,
        value: Option<&PropertyValue>,
    ) -> Result<(), PropertyError> {
        let property = self.get_by_id(id).ok_or(PropertyError::PropertyNotFound)?;
        let Some(value) = value else {
            return Ok(());
        };

        match (property.get_kind(), value) {
            (PropertyKind::Text, PropertyValue::Text(_))
            | (PropertyKind::Number, PropertyValue::Number(_))
            | (PropertyKind::Date, PropertyValue::Date(_))
            | (PropertyKind::Priority, PropertyValue::Priority(_))
            | (PropertyKind::Bool, PropertyValue::Bool(_)) => Ok(()),
            (PropertyKind::Choice, PropertyValue::Choice(option_id)) => property
                .get_option_by_id(*option_id)
                .map(|_| ())
                .ok_or(PropertyError::UnknownOptionId),
            _ => Err(PropertyError::WrongKind),
        }
    }

    /// Returns all properties, ordered by ID, which is the order they were added in.
    pub(crate) fn get_all(&self) -> Vec<&Property> {
        self.properties.values().collect()
    }

    /// Whether every property is consistent, is stored under its own ID, and has an ID
    /// below `next_id`.
    pub(crate) fn is_consistent(&self) -> bool {
        self.properties.iter().all(|(&id, property)| {
            property.get_id() == id && u32::from(id) < self.next_id && property.is_consistent()
        })
    }
}

impl Default for PropertyManager {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn get_all_follows_the_order_of_adding() {
        let mut manager = PropertyManager::new();
        let id_a = manager.add("A", PropertyKind::Text, &[]).unwrap();
        let id_b = manager.add("B", PropertyKind::Text, &[]).unwrap();
        let id_c = manager.add("A", PropertyKind::Date, &[]).unwrap();
        manager.remove(id_b);

        let result: Vec<u16> = manager
            .get_all()
            .iter()
            .map(|property| property.get_id())
            .collect();

        assert_eq!(result, vec![id_a, id_c]);
    }

    #[test]
    fn a_rejected_add_takes_no_id() {
        let mut manager = PropertyManager::new();

        let result = manager.add("  ", PropertyKind::Text, &[]);

        assert_eq!(result, Err(PropertyError::EmptyName));
        assert!(manager.is_unused());
        assert_eq!(manager.add("A", PropertyKind::Text, &[]), Ok(0));
    }

    #[test]
    fn add_without_free_id() {
        let mut manager = PropertyManager::new();
        manager.next_id = u32::from(u16::MAX) + 1;

        let result = manager.add("A", PropertyKind::Text, &[]);

        assert_eq!(result, Err(PropertyError::PropertyIdLimitReached));
        assert!(manager.get_all().is_empty());
    }

    #[test]
    fn update_missing() {
        let mut manager = PropertyManager::new();

        let result = manager.update(0, "A", &[]);

        assert_eq!(result, Err(PropertyError::PropertyNotFound));
    }

    #[test]
    fn a_removed_property_keeps_the_manager_used() {
        let mut manager = PropertyManager::new();
        let id = manager.add("A", PropertyKind::Text, &[]).unwrap();

        manager.remove(id);

        assert!(!manager.is_unused());
        assert_eq!(manager.add("B", PropertyKind::Text, &[]), Ok(1));
    }
}
