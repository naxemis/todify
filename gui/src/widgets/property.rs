// Copyright (c) 2026 naxemis
// AGPL 3.0

//! How the card properties of a list are worded. Core has no texts for the user,
//! so this module chooses them for the types and priorities, the values on a
//! card and the rejected options and values. The texts themselves are in the
//! catalog of [`crate::locale`].

use std::fmt;

use todify_core::errors::property_error::PropertyError;
use todify_core::models::card_sort::SortDirection;
use todify_core::models::property::{Property, PropertyKind};
use todify_core::models::property_value::{Priority, PropertyValue};

use crate::app::FieldValue;
use crate::locale::texts;

/// The name of a property type, as in `KIND_LABELS` of
/// `mockups/src/overlays/PropertyFormDialog.vue`.
pub(crate) fn kind_label(kind: PropertyKind) -> &'static str {
    let kinds = &texts().property.kinds;

    // No `_` arm: a new type must not compile until it has a label.
    match kind {
        PropertyKind::Text => &kinds.text,
        PropertyKind::Number => &kinds.number,
        PropertyKind::Date => &kinds.date,
        PropertyKind::Priority => &kinds.priority,
        PropertyKind::Bool => &kinds.checkbox,
        PropertyKind::Choice => &kinds.choice,
    }
}

/// What the property dialog says when core rejects its options. `None` for the
/// errors without a message, such as an empty property name.
pub(crate) fn options_error_text(error: &PropertyError) -> Option<&'static str> {
    // No `_` arm: a new error must not compile until this is decided for it.
    match error {
        PropertyError::NoOptions => Some(&texts().property.no_options),
        PropertyError::EmptyOptionName => Some(&texts().property.empty_option_name),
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
    let priorities = &texts().property.priorities;

    match priority {
        Priority::Low => &priorities.low,
        Priority::Medium => &priorities.medium,
        Priority::High => &priorities.high,
    }
}

/// What a card on the board shows for its `value` of `property`. `None` shows no
/// line: without a value, for an unchecked box, and for a value of another type
/// or of an option that the property does not have.
pub(crate) fn value_text(property: &Property, value: Option<&PropertyValue>) -> Option<String> {
    match (property.get_kind(), value?) {
        (PropertyKind::Text, PropertyValue::Text(text)) if !text.is_empty() => Some(text.clone()),
        (PropertyKind::Number, PropertyValue::Number(number)) => Some(number.to_string()),
        (PropertyKind::Date, PropertyValue::Date(date)) => Some(date.to_string()),
        (PropertyKind::Priority, &PropertyValue::Priority(priority)) => {
            Some(priority_label(priority).to_owned())
        }
        (PropertyKind::Bool, PropertyValue::Bool(true)) => Some(texts().property.yes.clone()),
        (PropertyKind::Choice, &PropertyValue::Choice(id)) => property
            .get_option_by_id(id)
            .map(|option| option.get_name().to_owned()),
        // Every type is named, so a new one does not compile without a text.
        (
            PropertyKind::Text
            | PropertyKind::Number
            | PropertyKind::Date
            | PropertyKind::Priority
            | PropertyKind::Bool
            | PropertyKind::Choice,
            _,
        ) => None,
    }
}

/// What the card dialog says under a field that core rejects. `None` for the
/// errors that no field causes.
pub(crate) fn value_error_text(error: &PropertyError) -> Option<&'static str> {
    // No `_` arm: a new error must not compile until this is decided for it.
    match error {
        PropertyError::InvalidNumber => Some(&texts().property.invalid_number),
        PropertyError::InvalidDate => Some(&texts().property.invalid_date),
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

impl<'a> ValueEntry<'a> {
    /// "None", then the priorities from the lowest. Core has no list of them, so
    /// a new one has to be added here by hand.
    pub(crate) fn priorities() -> Vec<Self> {
        let none = Self {
            value: FieldValue::Priority(None),
            label: &texts().property.none,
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
            label: &texts().property.none,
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

/// An entry of the property dropdown of the sort dialog. Two entries with the
/// same name differ by their ID.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct SortPropertyEntry<'a> {
    /// The ID of the property, `None` for "None".
    pub(crate) property_id: Option<u16>,
    label: &'a str,
}

impl<'a> SortPropertyEntry<'a> {
    /// "None", then `properties` in their order.
    pub(crate) fn all(properties: &[&'a Property]) -> Vec<Self> {
        let none = Self {
            property_id: None,
            label: &texts().property.none,
        };
        let properties = properties.iter().map(|property| Self {
            property_id: Some(property.get_id()),
            label: property.get_name(),
        });

        std::iter::once(none).chain(properties).collect()
    }
}

impl fmt::Display for SortPropertyEntry<'_> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.label)
    }
}

/// A sort direction as an entry of the direction dropdown. A wrapper, as
/// [`KindOption`] is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct DirectionOption(pub(crate) SortDirection);

impl DirectionOption {
    /// The entries of the dropdown, in their order.
    pub(crate) const ALL: [Self; 2] = [
        Self(SortDirection::Ascending),
        Self(SortDirection::Descending),
    ];
}

impl fmt::Display for DirectionOption {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let directions = &texts().property.directions;

        formatter.write_str(match self.0 {
            SortDirection::Ascending => &directions.ascending,
            SortDirection::Descending => &directions.descending,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use todify_core::managers::list_manager::ListManager;
    use todify_core::models::property::OptionDraft;

    /// The text for `value` of a new property of `kind`. A choice has the options
    /// `Open` (ID 0) and `Done` (ID 1).
    fn text_of(kind: PropertyKind, value: Option<PropertyValue>) -> Option<String> {
        let mut lists = ListManager::new();
        let list_id = lists.add("List").unwrap();
        let list = lists.get_mut_by_id(list_id).unwrap();
        let options = ["Open", "Done"].map(|name| OptionDraft {
            id: None,
            name: name.to_owned(),
        });
        let drafts: &[OptionDraft] = if kind == PropertyKind::Choice {
            &options
        } else {
            &[]
        };
        let property_id = list.add_property("Name", kind, drafts).unwrap();

        value_text(
            list.get_property_by_id(property_id).unwrap(),
            value.as_ref(),
        )
    }

    #[test]
    fn every_type_has_a_text() {
        let date = PropertyValue::parse(PropertyKind::Date, "2026-12-31").unwrap();
        let cases = [
            (
                PropertyKind::Text,
                Some(PropertyValue::Text("A note".to_owned())),
                "A note",
            ),
            (PropertyKind::Number, Some(PropertyValue::Number(-3)), "-3"),
            (PropertyKind::Date, date, "2026-12-31"),
            (
                PropertyKind::Priority,
                Some(PropertyValue::Priority(Priority::Medium)),
                "Medium",
            ),
            (PropertyKind::Bool, Some(PropertyValue::Bool(true)), "Yes"),
            (PropertyKind::Choice, Some(PropertyValue::Choice(1)), "Done"),
        ];

        for (kind, value, expected) in cases {
            assert_eq!(text_of(kind, value).as_deref(), Some(expected), "{kind:?}");
        }
    }

    #[test]
    fn a_card_without_a_value_to_show_has_no_text() {
        let cases = [
            (PropertyKind::Text, None),
            (PropertyKind::Text, Some(PropertyValue::Text(String::new()))),
            (PropertyKind::Bool, None),
            (PropertyKind::Bool, Some(PropertyValue::Bool(false))),
            (PropertyKind::Number, Some(PropertyValue::Bool(true))),
            (PropertyKind::Choice, Some(PropertyValue::Choice(9))),
        ];

        for (kind, value) in cases {
            let case = format!("{kind:?} {value:?}");

            assert_eq!(text_of(kind, value), None, "{case}");
        }
    }
}
