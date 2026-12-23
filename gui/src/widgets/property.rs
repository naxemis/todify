// Copyright (c) 2026 naxemis
// AGPL 3.0

//! How the card properties of a list are worded. Core has no texts for the user,
//! so the labels of the types are here.

use std::fmt;

use todify_core::models::property::PropertyKind;

/// The name of a property type, as in `KIND_LABELS` of
/// `mockups/src/overlays/PropertyFormDialog.vue`.
pub(crate) fn kind_label(kind: PropertyKind) -> &'static str {
    // No `_` arm: a new type must not compile until it has a label.
    match kind {
        PropertyKind::Text => "Text",
        PropertyKind::Number => "Number",
        PropertyKind::Date => "Date",
        PropertyKind::Priority => "Priority",
        PropertyKind::Choice => "Choice",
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
    pub(crate) const ALL: [Self; 4] = [
        Self(PropertyKind::Text),
        Self(PropertyKind::Number),
        Self(PropertyKind::Date),
        Self(PropertyKind::Priority),
    ];
}

impl fmt::Display for KindOption {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(kind_label(self.0))
    }
}
