// Copyright (c) 2026 naxemis
// AGPL 3.0

use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

use crate::errors::property_error::PropertyError;

/// The kind of value a property holds. It never changes after the property is created.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
pub enum PropertyKind {
    Text,
    Number,
    Date,
    Priority,
    /// True or false, such as a checkbox.
    Bool,
    /// One of the options defined by the property.
    Choice,
}

/// One option of a [`PropertyKind::Choice`] property.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct PropertyOption {
    id: u16,
    name: String,
}

impl PropertyOption {
    /// Returns the option's ID, unique within its property.
    pub fn get_id(&self) -> u16 {
        self.id
    }

    /// Returns the option's name.
    pub fn get_name(&self) -> &str {
        self.name.as_str()
    }
}

/// An option as the caller wants it to be, before the property accepts it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OptionDraft {
    /// The ID of an existing option to keep, or `None` for a new option.
    pub id: Option<u16>,
    pub name: String,
}

/// A property that every card of a list can fill in.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct Property {
    id: u16,
    name: String,
    kind: PropertyKind,
    /// In display order. Empty unless `kind` is [`PropertyKind::Choice`].
    options: Vec<PropertyOption>,
    /// Only grows, so the ID of a removed option is never given out again.
    next_option_id: u32,
}

impl Property {
    /// Creates a property with the given ID, name, kind, and options.
    ///
    /// Returns the same errors as [`Self::update`].
    pub(crate) fn new(
        id: u16,
        name: &str,
        kind: PropertyKind,
        drafts: &[OptionDraft],
    ) -> Result<Self, PropertyError> {
        let mut property = Self {
            id,
            name: String::new(),
            kind,
            options: Vec::new(),
            next_option_id: 0,
        };
        property.update(name, drafts)?;

        Ok(property)
    }

    /// Returns the property's ID, unique within its list.
    pub fn get_id(&self) -> u16 {
        self.id
    }

    /// Returns the property's name.
    pub fn get_name(&self) -> &str {
        self.name.as_str()
    }

    /// Returns the kind of the property's values.
    pub fn get_kind(&self) -> PropertyKind {
        self.kind
    }

    /// Returns the options in display order.
    pub fn get_options(&self) -> &[PropertyOption] {
        &self.options
    }

    /// Finds an option by its ID.
    ///
    /// Returns `None` if no option has that ID.
    pub fn get_option_by_id(&self, id: u16) -> Option<&PropertyOption> {
        self.options.iter().find(|option| option.id == id)
    }

    /// Replaces the name and all the options at once.
    ///
    /// Leading and trailing whitespace is removed from the names. The options take the
    /// order of `drafts`. A draft with an ID keeps that ID, a draft without one gets a
    /// new ID, and an option that no draft names is removed.
    ///
    /// Nothing changes when an error is returned: [`PropertyError::EmptyName`],
    /// [`PropertyError::EmptyOptionName`], [`PropertyError::NoOptions`],
    /// [`PropertyError::UnexpectedOptions`], [`PropertyError::UnknownOptionId`],
    /// [`PropertyError::DuplicateOptionId`], or [`PropertyError::OptionIdLimitReached`].
    pub(crate) fn update(
        &mut self,
        name: &str,
        drafts: &[OptionDraft],
    ) -> Result<(), PropertyError> {
        let name = name.trim();
        if name.is_empty() {
            return Err(PropertyError::EmptyName);
        }

        let (options, next_option_id) = self.build_options(drafts)?;

        self.name = name.to_owned();
        self.options = options;
        self.next_option_id = next_option_id;

        Ok(())
    }

    /// Returns the options and the ID counter that `drafts` lead to, without changing
    /// the property.
    fn build_options(
        &self,
        drafts: &[OptionDraft],
    ) -> Result<(Vec<PropertyOption>, u32), PropertyError> {
        match (self.kind, drafts.is_empty()) {
            (PropertyKind::Choice, true) => return Err(PropertyError::NoOptions),
            (PropertyKind::Choice, false) => {}
            (_, true) => return Ok((Vec::new(), self.next_option_id)),
            (_, false) => return Err(PropertyError::UnexpectedOptions),
        }

        let mut options = Vec::with_capacity(drafts.len());
        let mut kept_ids = BTreeSet::new();
        let mut next_option_id = self.next_option_id;

        for draft in drafts {
            let name = draft.name.trim();
            if name.is_empty() {
                return Err(PropertyError::EmptyOptionName);
            }

            let id = match draft.id {
                Some(id) => {
                    if self.get_option_by_id(id).is_none() {
                        return Err(PropertyError::UnknownOptionId);
                    }
                    // `insert` returns `false` if the ID is already in the set.
                    if !kept_ids.insert(id) {
                        return Err(PropertyError::DuplicateOptionId);
                    }
                    id
                }
                None => {
                    let id = u16::try_from(next_option_id)
                        .map_err(|_| PropertyError::OptionIdLimitReached)?;
                    next_option_id += 1;
                    id
                }
            };

            options.push(PropertyOption {
                id,
                name: name.to_owned(),
            });
        }

        Ok((options, next_option_id))
    }

    /// Whether the name and the option names are not empty, the option IDs are unique and
    /// below `next_option_id`, and there are options exactly for [`PropertyKind::Choice`].
    pub(crate) fn is_consistent(&self) -> bool {
        let has_fitting_options = match self.kind {
            PropertyKind::Choice => !self.options.is_empty(),
            PropertyKind::Text
            | PropertyKind::Number
            | PropertyKind::Date
            | PropertyKind::Priority
            | PropertyKind::Bool => self.options.is_empty(),
        };
        let mut ids = BTreeSet::new();

        !self.name.trim().is_empty()
            && has_fitting_options
            && self.options.iter().all(|option| {
                // `insert` returns `false` if the ID is already in the set.
                !option.name.trim().is_empty()
                    && u32::from(option.id) < self.next_option_id
                    && ids.insert(option.id)
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn new_option(name: &str) -> OptionDraft {
        OptionDraft {
            id: None,
            name: name.to_owned(),
        }
    }

    fn kept_option(id: u16, name: &str) -> OptionDraft {
        OptionDraft {
            id: Some(id),
            name: name.to_owned(),
        }
    }

    fn choice() -> Property {
        Property::new(
            0,
            "Status",
            PropertyKind::Choice,
            &[new_option("Open"), new_option("Done")],
        )
        .unwrap()
    }

    fn option_ids_and_names(property: &Property) -> Vec<(u16, &str)> {
        property
            .get_options()
            .iter()
            .map(|option| (option.get_id(), option.get_name()))
            .collect()
    }

    #[test]
    fn new_trims_names() {
        let property = Property::new(
            0,
            "  Status  ",
            PropertyKind::Choice,
            &[new_option("  Open  ")],
        )
        .unwrap();

        assert_eq!(property.get_name(), "Status");
        assert_eq!(option_ids_and_names(&property), vec![(0, "Open")]);
    }

    #[test]
    fn new_keeps_the_kind_without_options() {
        let kinds = [
            PropertyKind::Text,
            PropertyKind::Number,
            PropertyKind::Date,
            PropertyKind::Priority,
            PropertyKind::Bool,
        ];

        for kind in kinds {
            let property = Property::new(0, "Name", kind, &[]).unwrap();

            assert_eq!(property.get_kind(), kind);
            assert!(property.get_options().is_empty());
        }
    }

    #[test]
    fn new_rejects_an_empty_name() {
        let result = Property::new(0, "   ", PropertyKind::Text, &[]);

        assert_eq!(result, Err(PropertyError::EmptyName));
    }

    #[test]
    fn new_rejects_a_choice_without_options() {
        let result = Property::new(0, "Status", PropertyKind::Choice, &[]);

        assert_eq!(result, Err(PropertyError::NoOptions));
    }

    #[test]
    fn new_rejects_options_of_another_kind() {
        let result = Property::new(0, "Notes", PropertyKind::Text, &[new_option("Open")]);

        assert_eq!(result, Err(PropertyError::UnexpectedOptions));
    }

    #[test]
    fn new_rejects_an_option_id() {
        let result = Property::new(0, "Status", PropertyKind::Choice, &[kept_option(0, "Open")]);

        assert_eq!(result, Err(PropertyError::UnknownOptionId));
    }

    #[test]
    fn update_keeps_ids_of_renamed_and_moved_options() {
        let mut property = choice();

        property
            .update("State", &[kept_option(1, "Closed"), kept_option(0, "New")])
            .unwrap();

        assert_eq!(property.get_name(), "State");
        assert_eq!(
            option_ids_and_names(&property),
            vec![(1, "Closed"), (0, "New")]
        );
    }

    #[test]
    fn update_does_not_reuse_a_removed_option_id() {
        let mut property = choice();

        property
            .update("Status", &[kept_option(0, "Open")])
            .unwrap();
        property
            .update("Status", &[kept_option(0, "Open"), new_option("Blocked")])
            .unwrap();

        assert_eq!(
            option_ids_and_names(&property),
            vec![(0, "Open"), (2, "Blocked")]
        );
    }

    #[test]
    fn a_rejected_update_changes_nothing() {
        let cases = [
            ("  ", vec![new_option("A")], PropertyError::EmptyName),
            ("Other", vec![], PropertyError::NoOptions),
            (
                "Other",
                vec![new_option("A"), new_option("  ")],
                PropertyError::EmptyOptionName,
            ),
            (
                "Other",
                vec![new_option("A"), kept_option(9, "B")],
                PropertyError::UnknownOptionId,
            ),
            (
                "Other",
                vec![kept_option(0, "A"), kept_option(0, "B")],
                PropertyError::DuplicateOptionId,
            ),
        ];

        for (name, drafts, error) in cases {
            let mut property = choice();

            let result = property.update(name, &drafts);

            assert_eq!(result, Err(error));
            assert_eq!(property, choice());
        }
    }

    #[test]
    fn update_without_free_option_ids_changes_nothing() {
        let mut property = choice();
        property.next_option_id = u32::from(u16::MAX);
        let before = property.clone();

        // The first new option takes the last free ID, the second one has none.
        let result = property.update("Status", &[new_option("A"), new_option("B")]);

        assert_eq!(result, Err(PropertyError::OptionIdLimitReached));
        assert_eq!(property, before);
    }
}
