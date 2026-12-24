// Copyright (c) 2026 naxemis
// AGPL 3.0

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

use crate::models::property_value::PropertyValue;

#[derive(Serialize, Deserialize, Clone)]
pub struct Card {
    id: u16,
    name: String,
    description: String,
    card_place: u16,
    /// The filled-in properties of the list, by property ID.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    values: BTreeMap<u16, PropertyValue>,
}

impl Card {
    /// Creates a card with the given ID, name, and position.
    pub fn new(id: u16, name: String, card_place: u16) -> Self {
        Self {
            id,
            name,
            description: String::new(),
            card_place,
            values: BTreeMap::new(),
        }
    }

    /// Returns the card's ID.
    pub fn get_id(&self) -> u16 {
        self.id
    }

    /// Returns the card's name.
    pub fn get_name(&self) -> &str {
        self.name.as_str()
    }

    /// Returns the card's description.
    pub fn get_description(&self) -> &str {
        self.description.as_str()
    }

    /// Returns the card's position within its column.
    pub fn get_place(&self) -> u16 {
        self.card_place
    }

    /// Returns the card's value of the property with the given ID.
    ///
    /// Returns `None` if the card has no value of that property.
    pub fn get_value(&self, property_id: u16) -> Option<&PropertyValue> {
        self.values.get(&property_id)
    }

    /// Sets the value of a property, or clears it when `value` is `None`.
    ///
    /// Does not check the value against the property; `List` does that.
    pub(crate) fn set_value(&mut self, property_id: u16, value: Option<PropertyValue>) {
        match value {
            Some(value) => self.values.insert(property_id, value),
            None => self.values.remove(&property_id),
        };
    }

    pub(crate) fn rename(&mut self, new_name: &str) {
        self.name = new_name.to_owned();
    }

    pub(crate) fn change_description(&mut self, new_description: &str) {
        self.description = new_description.to_owned();
    }

    pub(crate) fn change_id(&mut self, new_id: u16) {
        self.id = new_id;
    }

    pub(crate) fn move_to(&mut self, new_place: u16) {
        self.card_place = new_place;
    }

    /// Whether the name is not empty. The values are not checked.
    pub(crate) fn is_consistent(&self) -> bool {
        !self.name.trim().is_empty()
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn rename() {
        let mut card = Card::new(0, String::from("A"), 0);
        card.rename("B");

        assert_eq!(card.get_name(), "B");
    }

    #[test]
    fn change_description() {
        let mut card = Card::new(0, String::from("A"), 0);
        card.change_description("D");

        assert_eq!(card.get_description(), "D");
    }

    #[test]
    fn move_to() {
        let mut card = Card::new(0, String::from("A"), 0);
        card.move_to(1);

        assert_eq!(card.get_place(), 1);
    }
}
