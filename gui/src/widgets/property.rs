// Copyright (c) 2026 naxemis
// AGPL 3.0

//! How the card properties of a list are worded. Core has no texts for the user,
//! so the labels of the types and priorities and the messages about rejected
//! options and values are here.

use std::fmt;

use todify_core::errors::property_error::PropertyError;
use todify_core::models::property::{Property, PropertyKind};
use todify_core::models::property_value::Priority;

use crate::app::FieldValue;

/// The name of a property type, as in `KIND_LABELS` of
/// `mockups/src/overlays/PropertyFormDialog.vue`.
pub(crate) fn kind_label(kind: PropertyKind) -> &'static str {
    // No `_` arm: a new type must not compile until it has a label.
    match kind {
        PropertyKind::Text => "Text",
        PropertyKind::Number => "Number",
        PropertyKind::Date => "Date",
        PropertyKind::Priority => "Priority",
        PropertyKind::Bool => "Checkbox",
        PropertyKind::Choice => "Choice",
    }
}

/// What the property dialog says when core rejects its options. `None` for the
/// errors without a message, such as an empty property name.
pub(crate) fn options_error_text(error: &PropertyError) -> Option<&'static str> {
    // No `_` arm: a new error must not compile until this is decided for it.
    match error {
        PropertyError::NoOptions => Some("Add at least one option"),
        PropertyError::EmptyOptionName => Some("Every option needs a name"),
        PropertyError::PropertyNotFound
        | PropertyError::EmptyName
        | PropertyError::UnexpectedOptions
        | PropertyError::UnknownOptionId
        | PropertyError::DuplicateOptionId
        | PropertyError::PropertyIdLimitReached
        | PropertyError::OptionIdLimitReached
        | PropertyError::WrongKind
        | PropertyError::InvalidNumber
        | PropertyError::InvalidDate
        | PropertyError::CardNotFound => None,
    }
}

/// A property type as an entry of the type dropdown, which shows its label. A
/// wrapper, because the label of an entry is its `to_string`, and core gives its
/// type none.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct KindOption(pub(crate) PropertyKind);

impl KindOption {
    /// The entries of the dropdown, in their order. Core has no list of the
    /// types, so a new one has to be added here by hand.
    pub(crate) const ALL: [Self; 6] = [
        Self(PropertyKind::Text),
        Self(PropertyKind::Number),
        Self(PropertyKind::Date),
        Self(PropertyKind::Priority),
        Self(PropertyKind::Bool),
        Self(PropertyKind::Choice),
    ];
}

impl fmt::Display for KindOption {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(kind_label(self.0))
    }
}

/// The name of a priority.
pub(crate) fn priority_label(priority: Priority) -> &'static str {
    match priority {
        Priority::Low => "Low",
        Priority::Medium => "Medium",
        Priority::High => "High",
    }
}

/// What the card dialog says under a field that core rejects. `None` for the
/// errors that no field causes.
pub(crate) fn value_error_text(error: &PropertyError) -> Option<&'static str> {
    // No `_` arm: a new error must not compile until this is decided for it.
    match error {
        PropertyError::InvalidNumber => Some("Enter a whole number"),
        PropertyError::InvalidDate => Some("Use the format YYYY-MM-DD"),
        PropertyError::PropertyNotFound
        | PropertyError::EmptyName
        | PropertyError::EmptyOptionName
        | PropertyError::NoOptions
        | PropertyError::UnexpectedOptions
        | PropertyError::UnknownOptionId
        | PropertyError::DuplicateOptionId
        | PropertyError::PropertyIdLimitReached
        | PropertyError::OptionIdLimitReached
        | PropertyError::WrongKind
        | PropertyError::CardNotFound => None,
    }
}

/// An entry of the dropdown of a priority or a choice field: what the field
/// holds when it is chosen, and the label it shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ValueEntry<'a> {
    pub(crate) value: FieldValue,
    label: &'a str,
}

/// The label of the entry that leaves the card without a value.
const NONE_LABEL: &str = "None";

impl<'a> ValueEntry<'a> {
    /// "None", then the priorities from the lowest. Core has no list of them, so
    /// a new one has to be added here by hand.
    pub(crate) fn priorities() -> Vec<Self> {
        let none = Self {
            value: FieldValue::Priority(None),
            label: NONE_LABEL,
        };
        let priorities = [Priority::Low, Priority::Medium, Priority::High].map(|priority| Self {
            value: FieldValue::Priority(Some(priority)),
            label: priority_label(priority),
        });

        std::iter::once(none).chain(priorities).collect()
    }

    /// "None", then the options of `property` in their order.
    pub(crate) fn options(property: &'a Property) -> Vec<Self> {
        let none = Self {
            value: FieldValue::Choice(None),
            label: NONE_LABEL,
        };
        let options = property.get_options().iter().map(|option| Self {
            value: FieldValue::Choice(Some(option.get_id())),
            label: option.get_name(),
        });

        std::iter::once(none).chain(options).collect()
    }
}

impl fmt::Display for ValueEntry<'_> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.label)
    }
}
