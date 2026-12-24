// Copyright (c) 2026 naxemis
// AGPL 3.0

use serde::{Deserialize, Serialize};

use crate::errors::card_error::CardError;
use crate::errors::card_move_error::CardMoveError;
use crate::errors::column_error::ColumnError;
use crate::errors::property_error::PropertyError;
use crate::managers::column_manager::ColumnManager;
use crate::managers::property_manager::PropertyManager;
use crate::models::card::Card;
use crate::models::card_sort::CardSort;
use crate::models::column::Column;
use crate::models::property::{OptionDraft, Property, PropertyKind};
use crate::models::property_value::PropertyValue;

/// A to-do list identified by a numeric ID and a name.
#[derive(Serialize, Deserialize, Clone)]
pub struct List {
    id: u16,
    name: String,
    column_manager: ColumnManager,
    #[serde(default, skip_serializing_if = "PropertyManager::is_unused")]
    property_manager: PropertyManager,
    /// `None` while the cards are in their manual order.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    card_sort: Option<CardSort>,
}

impl List {
    /// Creates a list with the given ID and name.
    pub(crate) fn new(id: u16, name: String) -> Self {
        Self {
            id,
            name,
            column_manager: ColumnManager::new(),
            property_manager: PropertyManager::new(),
            card_sort: None,
        }
    }

    /// Returns the list's ID.
    pub fn get_id(&self) -> u16 {
        self.id
    }

    /// Returns the list's name.
    pub fn get_name(&self) -> &str {
        self.name.as_str()
    }

    /// Replaces the list's name with `new_name`.
    pub(crate) fn rename(&mut self, new_name: &str) {
        self.name = new_name.to_owned();
    }

    /// Replaces the list's ID. The list has to be stored under the same ID.
    pub(crate) fn change_id(&mut self, new_id: u16) {
        self.id = new_id;
    }

    /// Adds a column to the list and returns its generated ID.
    ///
    /// Leading and trailing whitespace is removed from `name`.
    ///
    /// Returns [`ColumnError::ColumnIdLimitReached`] when no more column IDs
    /// are available, [`ColumnError::ColumnPlaceLimitReached`] when no more
    /// column places are available, or [`ColumnError::EmptyName`] when the
    /// trimmed name is empty.
    pub fn add_column(&mut self, name: &str) -> Result<u8, ColumnError> {
        self.column_manager.add(name)
    }

    /// Removes the column with the given ID.
    ///
    /// Returns the removed column, or [`ColumnError::ColumnNotFound`] if no
    /// column has that ID.
    pub fn remove_column(&mut self, id: u8) -> Result<Column, ColumnError> {
        self.column_manager
            .remove(id)
            .ok_or(ColumnError::ColumnNotFound)
    }

    /// Finds a column by its ID.
    ///
    /// Returns `None` if no column has that ID.
    pub fn get_column_by_id(&self, id: u8) -> Option<&Column> {
        self.column_manager.get_by_id(id)
    }

    pub(crate) fn get_column_by_id_mut(&mut self, id: u8) -> Option<&mut Column> {
        self.column_manager.get_mut_by_id(id)
    }

    /// Finds all columns whose names exactly match `name`.
    pub fn get_column_by_name(&self, name: &str) -> Vec<&Column> {
        self.column_manager.get_by_name(name)
    }

    /// Returns all columns, ordered by place.
    pub fn get_all_columns(&self) -> Vec<&Column> {
        self.column_manager.get_all()
    }

    /// Renames the column with the given ID.
    ///
    /// Leading and trailing whitespace is removed from `new_name`.
    ///
    /// Returns [`ColumnError::EmptyName`] if the trimmed name is empty, or
    /// [`ColumnError::ColumnNotFound`] if no column has that ID.
    pub fn rename_column(&mut self, id: u8, new_name: &str) -> Result<(), ColumnError> {
        self.column_manager.rename(id, new_name)
    }

    /// Moves a column to a new position and returns its final position.
    ///
    /// Columns between the old and new positions are shifted to preserve
    /// consecutive positions.
    ///
    /// Returns [`ColumnError::ColumnNotFound`] if no column has the given ID,
    /// or [`ColumnError::InvalidColumnPlace`] if `new_place` is outside the
    /// current range of column positions.
    pub fn move_column_to(&mut self, id: u8, new_place: u8) -> Result<u8, ColumnError> {
        self.column_manager.move_to(id, new_place)
    }

    /// Adds a property to the list and returns its generated ID.
    ///
    /// Leading and trailing whitespace is removed from the names. For
    /// [`PropertyKind::Choice`], `options` must hold at least one draft, none with an
    /// ID. For the other kinds it must be empty.
    ///
    /// Returns [`PropertyError::EmptyName`], [`PropertyError::EmptyOptionName`],
    /// [`PropertyError::NoOptions`], [`PropertyError::UnexpectedOptions`],
    /// [`PropertyError::UnknownOptionId`], [`PropertyError::PropertyIdLimitReached`],
    /// or [`PropertyError::OptionIdLimitReached`].
    pub fn add_property(
        &mut self,
        name: &str,
        kind: PropertyKind,
        options: &[OptionDraft],
    ) -> Result<u16, PropertyError> {
        self.property_manager.add(name, kind, options)
    }

    /// Replaces the name and all the options of a property. Its kind cannot change.
    ///
    /// Leading and trailing whitespace is removed from the names. The options take the
    /// order of `options`. A draft with an ID keeps that ID, a draft without one gets a
    /// new ID, and an option that no draft names is removed. Cards with a removed
    /// option lose their value of this property.
    ///
    /// Nothing changes when an error is returned:
    /// [`PropertyError::PropertyNotFound`], [`PropertyError::EmptyName`],
    /// [`PropertyError::EmptyOptionName`], [`PropertyError::NoOptions`],
    /// [`PropertyError::UnexpectedOptions`], [`PropertyError::UnknownOptionId`],
    /// [`PropertyError::DuplicateOptionId`], or [`PropertyError::OptionIdLimitReached`].
    pub fn update_property(
        &mut self,
        id: u16,
        name: &str,
        options: &[OptionDraft],
    ) -> Result<(), PropertyError> {
        self.property_manager.update(id, name, options)?;
        // The options that stay are the ones a draft names. New options got IDs that
        // no card has.
        self.clear_values_if(id, |value| {
            matches!(value, PropertyValue::Choice(option_id)
                if !options.iter().any(|draft| draft.id == Some(*option_id)))
        });

        Ok(())
    }

    /// Removes the property with the given ID, along with its values on all cards. If
    /// the cards are sorted by it, they go back to their manual order.
    ///
    /// Returns the removed property, or [`PropertyError::PropertyNotFound`] if no
    /// property has that ID.
    pub fn remove_property(&mut self, id: u16) -> Result<Property, PropertyError> {
        let property = self
            .property_manager
            .remove(id)
            .ok_or(PropertyError::PropertyNotFound)?;
        self.clear_values_if(id, |_| true);
        if self.card_sort.is_some_and(|sort| sort.property_id == id) {
            self.card_sort = None;
        }

        Ok(property)
    }

    /// Finds a property by its ID.
    ///
    /// Returns `None` if no property has that ID.
    pub fn get_property_by_id(&self, id: u16) -> Option<&Property> {
        self.property_manager.get_by_id(id)
    }

    /// Returns all properties, in the order they were added.
    pub fn get_all_properties(&self) -> Vec<&Property> {
        self.property_manager.get_all()
    }

    /// Returns how the cards of the list are sorted.
    ///
    /// Returns `None` if they are in their manual order. That is also the case when the
    /// sorting names a property that the list does not have, which only a hand-edited
    /// file can hold.
    pub fn get_card_sort(&self) -> Option<CardSort> {
        self.card_sort
            .filter(|sort| self.get_property_by_id(sort.property_id).is_some())
    }

    /// Sorts the cards of the list by `sort`, or puts them back in their manual order
    /// when it is `None`. No card changes its place.
    ///
    /// Returns [`PropertyError::PropertyNotFound`] if no property has the ID that `sort`
    /// names. Nothing changes then.
    pub fn set_card_sort(&mut self, sort: Option<CardSort>) -> Result<(), PropertyError> {
        if sort.is_some_and(|sort| self.get_property_by_id(sort.property_id).is_none()) {
            return Err(PropertyError::PropertyNotFound);
        }
        self.card_sort = sort;

        Ok(())
    }

    /// Orders `cards` by the sorting of the list. Without one they are left as they are.
    ///
    /// Cards that compare equal keep the order they came in, so cards given in the order
    /// of their places, as [`Column::get_all_cards`] returns them, stay in it. The cards
    /// do not have to be from one column, so that a card dragged from another column can
    /// be shown where it would end up.
    pub fn sort_cards(&self, cards: &mut [&Card]) {
        let Some(sort) = self.card_sort else {
            return;
        };
        // Missing only in a hand-edited file.
        let Some(property) = self.get_property_by_id(sort.property_id) else {
            return;
        };

        sort.sort_cards(property, cards);
    }

    /// Sets a card's value of a property, or clears it when `value` is `None`.
    ///
    /// [`PropertyValue::Bool`] with `false` clears it too, so that an unchecked box and
    /// one that was never checked are saved the same way.
    ///
    /// Nothing changes when an error is returned:
    /// [`PropertyError::PropertyNotFound`], [`PropertyError::WrongKind`] if the value
    /// does not fit the kind of the property, [`PropertyError::UnknownOptionId`], or
    /// [`PropertyError::CardNotFound`] if the column or card does not exist.
    pub fn set_card_value(
        &mut self,
        column_id: u8,
        card_id: u16,
        property_id: u16,
        value: Option<PropertyValue>,
    ) -> Result<(), PropertyError> {
        self.property_manager
            .check_value(property_id, value.as_ref())?;
        // After the check, so `false` for another kind of property is still an error.
        let value = value.filter(|value| *value != PropertyValue::Bool(false));
        self.get_column_by_id_mut(column_id)
            .and_then(|column| column.get_card_by_id_mut(card_id))
            .ok_or(PropertyError::CardNotFound)?
            .set_value(property_id, value);

        Ok(())
    }

    /// Returns how many cards, in all columns, have the given option as their value of
    /// the property.
    pub fn count_cards_with_option(&self, property_id: u16, option_id: u16) -> usize {
        let value = PropertyValue::Choice(option_id);

        self.get_all_columns()
            .into_iter()
            .flat_map(|column| column.get_all_cards())
            .filter(|card| card.get_value(property_id) == Some(&value))
            .count()
    }

    /// Clears the value of a property on every card where `should_clear` returns `true`
    /// for it.
    fn clear_values_if(&mut self, property_id: u16, should_clear: impl Fn(&PropertyValue) -> bool) {
        // Collected first, because the columns cannot stay borrowed while they change.
        let column_ids: Vec<u8> = self
            .get_all_columns()
            .iter()
            .map(|column| column.get_id())
            .collect();

        for column_id in column_ids {
            let Some(column) = self.get_column_by_id_mut(column_id) else {
                continue;
            };

            for card in column.get_all_cards_mut() {
                if card.get_value(property_id).is_some_and(&should_clear) {
                    card.set_value(property_id, None);
                }
            }
        }
    }

    /// Adds a new card to the end of the given column and returns its ID.
    ///
    /// Returns [`CardError::CardNotFound`] if no column has `column_id`.
    pub fn add_card(&mut self, column_id: u8, name: &str) -> Result<u16, CardError> {
        self.get_column_by_id_mut(column_id)
            .ok_or(CardError::CardNotFound)?
            .add_card(name)
    }

    /// Removes a card from the given column.
    ///
    /// Cards after the removed card are shifted one place to the left.
    /// Returns `None` if the column or card does not exist.
    pub fn remove_card(&mut self, column_id: u8, card_id: u16) -> Option<Card> {
        self.get_column_by_id_mut(column_id)?.remove_card(card_id)
    }

    /// Finds a card by its ID in the given column.
    pub fn get_card_by_id(&self, column_id: u8, card_id: u16) -> Option<&Card> {
        self.get_column_by_id(column_id)?.get_card_by_id(card_id)
    }

    /// Finds all cards whose names exactly match `name` in the given column.
    pub fn get_card_by_name(&self, column_id: u8, name: &str) -> Vec<&Card> {
        self.get_column_by_id(column_id)
            .map_or_else(Vec::new, |column| column.get_card_by_name(name))
    }

    /// Renames a card in the given column.
    ///
    /// Leading and trailing whitespace is removed from `new_name`.
    ///
    /// Returns [`CardError::CardNotFound`] if the column or card does not
    /// exist, or [`CardError::EmptyName`] if the trimmed name is empty.
    pub fn rename_card(
        &mut self,
        column_id: u8,
        card_id: u16,
        new_name: &str,
    ) -> Result<(), CardError> {
        self.get_column_by_id_mut(column_id)
            .ok_or(CardError::CardNotFound)?
            .rename_card(card_id, new_name)
    }

    /// Replaces a card's description in the given column.
    ///
    /// Returns [`CardError::CardNotFound`] if the column or card does not
    /// exist.
    pub fn change_card_description(
        &mut self,
        column_id: u8,
        card_id: u16,
        new_description: &str,
    ) -> Result<(), CardError> {
        self.get_column_by_id_mut(column_id)
            .ok_or(CardError::CardNotFound)?
            .change_card_description(card_id, new_description)
    }

    /// Moves a card to a new position within its column.
    ///
    /// Cards between the old and new positions are shifted to preserve
    /// consecutive positions.
    ///
    /// Returns the card's final position, or [`CardError`] if the column,
    /// card, or target position is invalid.
    pub fn move_card_in_column(
        &mut self,
        column_id: u8,
        card_id: u16,
        new_place: u16,
    ) -> Result<u16, CardError> {
        self.get_column_by_id_mut(column_id)
            .ok_or(CardError::CardNotFound)?
            .move_card_to(card_id, new_place)
    }

    /// Moves a card from one column to another.
    ///
    /// The card keeps its name, description, and property values. Its position is
    /// updated to `target_place` in the target column.
    ///
    /// Returns the card's ID after the move. A card moved to another column
    /// gets a new ID there; a card moved within its column keeps its ID.
    ///
    /// Returns [`CardMoveError::SourceColumnNotFound`] if the source column
    /// does not exist, [`CardMoveError::TargetColumnNotFound`] if the target
    /// column does not exist, [`CardMoveError::CardNotFound`] if the card does
    /// not exist in the source column, [`CardMoveError::InvalidCardPlace`] if
    /// the target position is invalid,
    /// [`CardMoveError::CardIdLimitReached`] if the target column has no free
    /// card ID, or [`CardMoveError::CardPlaceLimitReached`] if it has no free
    /// card position. Nothing changes when an error is returned.
    pub fn move_card_to_column(
        &mut self,
        source_column_id: u8,
        card_id: u16,
        target_column_id: u8,
        target_place: u16,
    ) -> Result<u16, CardMoveError> {
        if self.get_column_by_id(source_column_id).is_none() {
            return Err(CardMoveError::SourceColumnNotFound);
        }

        if self.get_column_by_id(target_column_id).is_none() {
            return Err(CardMoveError::TargetColumnNotFound);
        }

        if self
            .get_column_by_id(source_column_id)
            .unwrap()
            .get_card_by_id(card_id)
            .is_none()
        {
            return Err(CardMoveError::CardNotFound);
        }

        if source_column_id == target_column_id {
            return self
                .move_card_in_column(source_column_id, card_id, target_place)
                .map(|_| card_id)
                .map_err(|error| match error {
                    CardError::CardNotFound => CardMoveError::CardNotFound,
                    CardError::InvalidCardPlace => CardMoveError::InvalidCardPlace,
                    _ => unreachable!(),
                });
        }

        let target_column = self.get_column_by_id(target_column_id).unwrap();
        target_column.can_insert_card(target_place)?;

        let removed_card = {
            let source_column = self.get_column_by_id_mut(source_column_id).unwrap();
            source_column.remove_card(card_id).unwrap()
        };

        let target_column = self.get_column_by_id_mut(target_column_id).unwrap();
        target_column.insert_card(removed_card, target_place)
    }

    /// Whether the name is not empty and the columns and the property definitions are
    /// consistent.
    ///
    /// The card values and the sorting are not checked against the definitions: a value
    /// that no definition matches and sorting by a missing property are tolerated.
    pub(crate) fn is_consistent(&self) -> bool {
        !self.name.trim().is_empty()
            && self.column_manager.is_consistent()
            && self.property_manager.is_consistent()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::card_sort::SortDirection;
    use crate::models::property_value::Priority;

    #[test]
    fn rename() {
        let mut list = List::new(1, String::from("A"));
        list.rename("B");

        assert_eq!(list.get_name(), "B");
    }

    #[test]
    fn property_operations() {
        let mut list = List::new(1, String::from("List"));

        let id = list.add_property("Notes", PropertyKind::Text, &[]).unwrap();
        list.update_property(id, " Comments ", &[]).unwrap();

        assert_eq!(list.get_property_by_id(id).unwrap().get_name(), "Comments");
        assert_eq!(list.get_all_properties().len(), 1);
        assert!(list.remove_property(id).is_ok());
        assert!(list.get_property_by_id(id).is_none());
        assert_eq!(
            list.remove_property(id),
            Err(PropertyError::PropertyNotFound)
        );
    }

    /// A list with two columns and one card in each.
    fn list_with_two_cards() -> (List, [(u8, u16); 2]) {
        let mut list = List::new(1, String::from("List"));
        let cards = ["First", "Second"].map(|name| {
            let column_id = list.add_column(name).unwrap();
            let card_id = list.add_card(column_id, name).unwrap();
            (column_id, card_id)
        });

        (list, cards)
    }

    /// Adds a choice property with the options `Open` (ID 0) and `Done` (ID 1).
    fn add_status(list: &mut List) -> u16 {
        let options = ["Open", "Done"].map(|name| OptionDraft {
            id: None,
            name: name.to_owned(),
        });

        list.add_property("Status", PropertyKind::Choice, &options)
            .unwrap()
    }

    fn value_of(list: &List, (column_id, card_id): (u8, u16), id: u16) -> Option<&PropertyValue> {
        list.get_card_by_id(column_id, card_id)
            .unwrap()
            .get_value(id)
    }

    #[test]
    fn set_card_value_of_every_kind() {
        let (mut list, [card, other_card]) = list_with_two_cards();
        let date = PropertyValue::parse(PropertyKind::Date, "2026-12-31")
            .unwrap()
            .unwrap();
        let values = [
            (PropertyKind::Text, PropertyValue::Text(String::from("A"))),
            (PropertyKind::Number, PropertyValue::Number(3)),
            (PropertyKind::Date, date),
            (
                PropertyKind::Priority,
                PropertyValue::Priority(Priority::High),
            ),
            (PropertyKind::Bool, PropertyValue::Bool(true)),
        ];
        let mut expected = Vec::new();
        for (kind, value) in values {
            let id = list.add_property("Name", kind, &[]).unwrap();
            expected.push((id, value));
        }
        expected.push((add_status(&mut list), PropertyValue::Choice(1)));

        for (id, value) in &expected {
            list.set_card_value(card.0, card.1, *id, Some(value.clone()))
                .unwrap();
        }

        for (id, value) in &expected {
            assert_eq!(value_of(&list, card, *id), Some(value));
            assert_eq!(value_of(&list, other_card, *id), None);
        }
    }

    #[test]
    fn set_card_value_without_value_clears_it() {
        let (mut list, [card, _]) = list_with_two_cards();
        let id = add_status(&mut list);
        list.set_card_value(card.0, card.1, id, Some(PropertyValue::Choice(0)))
            .unwrap();

        list.set_card_value(card.0, card.1, id, None).unwrap();

        assert_eq!(value_of(&list, card, id), None);
    }

    #[test]
    fn unchecking_a_box_leaves_no_value() {
        let (mut list, [card, other_card]) = list_with_two_cards();
        let id = list.add_property("Paid", PropertyKind::Bool, &[]).unwrap();
        list.set_card_value(card.0, card.1, id, Some(PropertyValue::Bool(true)))
            .unwrap();

        for (column_id, card_id) in [card, other_card] {
            list.set_card_value(column_id, card_id, id, Some(PropertyValue::Bool(false)))
                .unwrap();
        }

        assert_eq!(value_of(&list, card, id), None);
        assert_eq!(value_of(&list, other_card, id), None);
    }

    #[test]
    fn a_rejected_card_value_changes_nothing() {
        let (mut list, [card, _]) = list_with_two_cards();
        let id = add_status(&mut list);
        list.set_card_value(card.0, card.1, id, Some(PropertyValue::Choice(0)))
            .unwrap();

        let cases = [
            (card, id, PropertyValue::Number(1), PropertyError::WrongKind),
            (
                card,
                id,
                PropertyValue::Bool(false),
                PropertyError::WrongKind,
            ),
            (
                card,
                id,
                PropertyValue::Choice(9),
                PropertyError::UnknownOptionId,
            ),
            (
                card,
                id + 1,
                PropertyValue::Choice(1),
                PropertyError::PropertyNotFound,
            ),
            (
                (card.0, card.1 + 1),
                id,
                PropertyValue::Choice(1),
                PropertyError::CardNotFound,
            ),
        ];
        for ((column_id, card_id), property_id, value, error) in cases {
            let result = list.set_card_value(column_id, card_id, property_id, Some(value));

            assert_eq!(result, Err(error));
        }

        assert_eq!(value_of(&list, card, id), Some(&PropertyValue::Choice(0)));
    }

    #[test]
    fn remove_property_clears_its_values_in_all_columns() {
        let (mut list, cards) = list_with_two_cards();
        let status = add_status(&mut list);
        let number = list
            .add_property("Number", PropertyKind::Number, &[])
            .unwrap();
        for (column_id, card_id) in cards {
            list.set_card_value(column_id, card_id, status, Some(PropertyValue::Choice(0)))
                .unwrap();
            list.set_card_value(column_id, card_id, number, Some(PropertyValue::Number(1)))
                .unwrap();
        }

        list.remove_property(status).unwrap();

        for card in cards {
            assert_eq!(value_of(&list, card, status), None);
            assert_eq!(
                value_of(&list, card, number),
                Some(&PropertyValue::Number(1))
            );
        }
    }

    #[test]
    fn update_property_clears_only_the_values_of_removed_options() {
        let (mut list, [open_card, done_card]) = list_with_two_cards();
        let id = add_status(&mut list);
        for ((column_id, card_id), option_id) in [(open_card, 0), (done_card, 1)] {
            list.set_card_value(
                column_id,
                card_id,
                id,
                Some(PropertyValue::Choice(option_id)),
            )
            .unwrap();
        }
        let kept = OptionDraft {
            id: Some(1),
            name: String::from("Closed"),
        };

        list.update_property(id, "State", &[kept]).unwrap();

        assert_eq!(value_of(&list, open_card, id), None);
        assert_eq!(
            value_of(&list, done_card, id),
            Some(&PropertyValue::Choice(1))
        );
    }

    #[test]
    fn a_rejected_property_update_keeps_the_values() {
        let (mut list, [card, _]) = list_with_two_cards();
        let id = add_status(&mut list);
        list.set_card_value(card.0, card.1, id, Some(PropertyValue::Choice(0)))
            .unwrap();

        let result = list.update_property(id, "State", &[]);

        assert_eq!(result, Err(PropertyError::NoOptions));
        assert_eq!(value_of(&list, card, id), Some(&PropertyValue::Choice(0)));
    }

    /// A list with one column of cards that have the given numbers, and the IDs of the
    /// column and of the number property.
    fn list_with_numbers(numbers: &[i64]) -> (List, u8, u16) {
        let mut list = List::new(1, String::from("List"));
        let column_id = list.add_column("Column").unwrap();
        let property_id = list
            .add_property("Number", PropertyKind::Number, &[])
            .unwrap();
        for number in numbers {
            let card_id = list.add_card(column_id, "Card").unwrap();
            let value = Some(PropertyValue::Number(*number));
            list.set_card_value(column_id, card_id, property_id, value)
                .unwrap();
        }

        (list, column_id, property_id)
    }

    fn sort_by(property_id: u16, direction: SortDirection) -> Option<CardSort> {
        Some(CardSort {
            property_id,
            direction,
        })
    }

    /// The places of the cards of a column, in the order that the list shows them.
    fn shown_places(list: &List, column_id: u8) -> Vec<u16> {
        let mut cards = list.get_column_by_id(column_id).unwrap().get_all_cards();
        list.sort_cards(&mut cards);

        cards.iter().map(|card| card.get_place()).collect()
    }

    #[test]
    fn sorting_changes_no_place_and_clearing_it_brings_back_the_manual_order() {
        let (mut list, column_id, property_id) = list_with_numbers(&[2, 3, 1]);

        list.set_card_sort(sort_by(property_id, SortDirection::Ascending))
            .unwrap();

        assert_eq!(shown_places(&list, column_id), vec![2, 0, 1]);
        let places: Vec<u16> = list
            .get_column_by_id(column_id)
            .unwrap()
            .get_all_cards()
            .iter()
            .map(|card| card.get_place())
            .collect();
        assert_eq!(places, vec![0, 1, 2]);

        list.set_card_sort(None).unwrap();

        assert_eq!(list.get_card_sort(), None);
        assert_eq!(shown_places(&list, column_id), vec![0, 1, 2]);
    }

    #[test]
    fn cards_with_equal_values_are_shown_in_the_order_of_their_places() {
        let (mut list, column_id, property_id) = list_with_numbers(&[1, 2, 1, 2]);
        // The card that was added last now comes first.
        list.move_card_in_column(column_id, 3, 0).unwrap();

        list.set_card_sort(sort_by(property_id, SortDirection::Ascending))
            .unwrap();
        let ascending = shown_places(&list, column_id);
        list.set_card_sort(sort_by(property_id, SortDirection::Descending))
            .unwrap();
        let descending = shown_places(&list, column_id);

        assert_eq!(ascending, vec![1, 3, 0, 2]);
        assert_eq!(descending, vec![0, 2, 1, 3]);
    }

    #[test]
    fn a_card_from_another_column_is_sorted_with_the_rest() {
        let (mut list, column_id, property_id) = list_with_numbers(&[1, 3]);
        let other_column_id = list.add_column("Other").unwrap();
        let card_id = list.add_card(other_column_id, "Dragged").unwrap();
        list.set_card_value(
            other_column_id,
            card_id,
            property_id,
            Some(PropertyValue::Number(2)),
        )
        .unwrap();
        list.set_card_sort(sort_by(property_id, SortDirection::Ascending))
            .unwrap();
        let mut cards = list.get_column_by_id(column_id).unwrap().get_all_cards();
        cards.push(list.get_card_by_id(other_column_id, card_id).unwrap());

        list.sort_cards(&mut cards);

        let names: Vec<&str> = cards.iter().map(|card| card.get_name()).collect();
        assert_eq!(names, vec!["Card", "Dragged", "Card"]);
    }

    #[test]
    fn sorting_by_an_unknown_property_is_rejected_and_changes_nothing() {
        let (mut list, _, property_id) = list_with_numbers(&[]);
        let sort = sort_by(property_id, SortDirection::Descending);
        list.set_card_sort(sort).unwrap();

        let result = list.set_card_sort(sort_by(property_id + 1, SortDirection::Ascending));

        assert_eq!(result, Err(PropertyError::PropertyNotFound));
        assert_eq!(list.get_card_sort(), sort);
    }

    #[test]
    fn removing_the_sorted_property_clears_the_sorting() {
        let (mut list, column_id, property_id) = list_with_numbers(&[2, 1]);
        list.set_card_sort(sort_by(property_id, SortDirection::Ascending))
            .unwrap();

        list.remove_property(property_id).unwrap();

        assert_eq!(list.card_sort, None);
        assert_eq!(shown_places(&list, column_id), vec![0, 1]);
    }

    #[test]
    fn removing_another_property_keeps_the_sorting() {
        let (mut list, _, property_id) = list_with_numbers(&[]);
        let other_id = list.add_property("Notes", PropertyKind::Text, &[]).unwrap();
        let sort = sort_by(property_id, SortDirection::Ascending);
        list.set_card_sort(sort).unwrap();

        list.remove_property(other_id).unwrap();

        assert_eq!(list.get_card_sort(), sort);
    }

    #[test]
    fn count_cards_with_option() {
        let (mut list, cards) = list_with_two_cards();
        let id = add_status(&mut list);
        for (column_id, card_id) in cards {
            list.set_card_value(column_id, card_id, id, Some(PropertyValue::Choice(1)))
                .unwrap();
        }

        assert_eq!(list.count_cards_with_option(id, 1), 2);
        assert_eq!(list.count_cards_with_option(id, 0), 0);
        assert_eq!(list.count_cards_with_option(id + 1, 1), 0);
    }

    #[test]
    fn move_card_to_column_keeps_values() {
        let (mut list, [(source_column_id, card_id), (target_column_id, _)]) =
            list_with_two_cards();
        let id = add_status(&mut list);
        list.set_card_value(
            source_column_id,
            card_id,
            id,
            Some(PropertyValue::Choice(1)),
        )
        .unwrap();

        let new_card_id = list
            .move_card_to_column(source_column_id, card_id, target_column_id, 0)
            .unwrap();

        assert_eq!(
            value_of(&list, (target_column_id, new_card_id), id),
            Some(&PropertyValue::Choice(1))
        );
    }

    #[test]
    fn check_for_column() {
        let mut list = List::new(1, String::from("A"));

        assert!(!list.get_column_by_id(0).is_some());

        let column_id = list.add_column("B").unwrap();

        assert!(list.get_column_by_id(column_id).is_some());
    }

    #[test]
    fn get_all_columns() {
        let mut list = List::new(1, String::from("A"));
        let column_id = list.add_column("B").unwrap();

        let result = list.get_all_columns();

        assert_eq!(result.len(), 1);
        assert_eq!(result[0].get_id(), column_id);
    }

    #[test]
    fn move_card_to_column() {
        let mut list = List::new(1, String::from("List"));

        let source_column_id = list.add_column("Source").unwrap();
        let target_column_id = list.add_column("Target").unwrap();

        let card_id = list
            .get_column_by_id_mut(source_column_id)
            .unwrap()
            .add_card("Card")
            .unwrap();

        let result = list.move_card_to_column(source_column_id, card_id, target_column_id, 0);

        let new_card_id = result.unwrap();

        assert!(
            list.get_column_by_id(source_column_id)
                .unwrap()
                .get_card_by_id(card_id)
                .is_none()
        );

        let moved_card = list
            .get_column_by_id(target_column_id)
            .unwrap()
            .get_card_by_id(new_card_id)
            .unwrap();

        assert_eq!(moved_card.get_id(), new_card_id);
        assert_eq!(moved_card.get_name(), "Card");
        assert_eq!(moved_card.get_place(), 0);
    }

    #[test]
    fn move_card_to_column_with_taken_id() {
        let mut list = List::new(1, String::from("List"));
        let source_column_id = list.add_column("Source").unwrap();
        let target_column_id = list.add_column("Target").unwrap();
        let card_id = list.add_card(source_column_id, "Card").unwrap();
        list.change_card_description(source_column_id, card_id, "Description")
            .unwrap();
        let other_card_id = list.add_card(target_column_id, "Other").unwrap();
        assert_eq!(card_id, other_card_id);

        let new_card_id = list
            .move_card_to_column(source_column_id, card_id, target_column_id, 1)
            .unwrap();

        assert_ne!(new_card_id, other_card_id);
        let moved_card = list.get_card_by_id(target_column_id, new_card_id).unwrap();
        assert_eq!(moved_card.get_name(), "Card");
        assert_eq!(moved_card.get_description(), "Description");
        assert_eq!(moved_card.get_place(), 1);
    }

    #[test]
    fn add_card_after_move_keeps_moved_card() {
        let mut list = List::new(1, String::from("List"));
        let source_column_id = list.add_column("Source").unwrap();
        let target_column_id = list.add_column("Target").unwrap();
        let card_id = list.add_card(source_column_id, "Moved").unwrap();

        let moved_card_id = list
            .move_card_to_column(source_column_id, card_id, target_column_id, 0)
            .unwrap();
        let added_card_id = list.add_card(target_column_id, "Added").unwrap();

        assert_ne!(added_card_id, moved_card_id);
        let moved_card = list
            .get_card_by_id(target_column_id, moved_card_id)
            .unwrap();
        assert_eq!(moved_card.get_name(), "Moved");
        let added_card = list
            .get_card_by_id(target_column_id, added_card_id)
            .unwrap();
        assert_eq!(added_card.get_name(), "Added");
    }

    #[test]
    fn move_card_to_column_without_free_id_changes_nothing() {
        let mut list = List::new(1, String::from("List"));
        let source_column_id = list.add_column("Source").unwrap();
        let target_column_id = list.add_column("Target").unwrap();
        let card_id = list.add_card(source_column_id, "Card").unwrap();
        for _ in 0..=u16::MAX {
            list.add_card(target_column_id, "Filler").unwrap();
        }
        // Free a position, so that only the IDs are used up.
        list.remove_card(target_column_id, u16::MAX).unwrap();

        let result = list.move_card_to_column(source_column_id, card_id, target_column_id, 0);

        assert_eq!(result, Err(CardMoveError::CardIdLimitReached));
        let source_card = list.get_card_by_id(source_column_id, card_id).unwrap();
        assert_eq!(source_card.get_name(), "Card");
        assert_eq!(source_card.get_place(), 0);
        let target_cards = list
            .get_column_by_id(target_column_id)
            .unwrap()
            .get_all_cards();
        assert_eq!(target_cards.len(), usize::from(u16::MAX));
        assert_eq!(target_cards[0].get_id(), 0);
        assert_eq!(target_cards[0].get_place(), 0);
    }

    #[test]
    fn move_card_to_column_with_invalid_place_keeps_card_in_source() {
        let mut list = List::new(1, String::from("List"));
        let source_column_id = list.add_column("Source").unwrap();
        let target_column_id = list.add_column("Target").unwrap();
        let card_id = list.add_card(source_column_id, "Card").unwrap();

        let result = list.move_card_to_column(source_column_id, card_id, target_column_id, 1);

        assert_eq!(result, Err(CardMoveError::InvalidCardPlace));
        assert!(list.get_card_by_id(source_column_id, card_id).is_some());
        assert!(
            list.get_column_by_id(target_column_id)
                .unwrap()
                .get_all_cards()
                .is_empty()
        );
    }

    #[test]
    fn move_card_to_column_within_column_keeps_id() {
        let mut list = List::new(1, String::from("List"));
        let column_id = list.add_column("Column").unwrap();
        list.add_card(column_id, "First").unwrap();
        let card_id = list.add_card(column_id, "Second").unwrap();

        let result = list.move_card_to_column(column_id, card_id, column_id, 0);

        assert_eq!(result, Ok(card_id));
        assert_eq!(
            list.get_card_by_id(column_id, card_id).unwrap().get_place(),
            0
        );
    }

    #[test]
    fn card_operations() {
        let mut list = List::new(1, String::from("List"));
        let column_id = list.add_column("Column").unwrap();

        let card_id = list.add_card(column_id, " Card ").unwrap();
        assert_eq!(
            list.get_card_by_id(column_id, card_id).unwrap().get_name(),
            "Card"
        );
        assert_eq!(list.get_card_by_name(column_id, "Card").len(), 1);

        list.rename_card(column_id, card_id, " Renamed ").unwrap();
        list.change_card_description(column_id, card_id, "Description")
            .unwrap();
        let card = list.get_card_by_id(column_id, card_id).unwrap();
        assert_eq!(card.get_name(), "Renamed");
        assert_eq!(card.get_description(), "Description");

        let second_card_id = list.add_card(column_id, "Second").unwrap();
        assert_eq!(
            list.move_card_in_column(column_id, second_card_id, 0),
            Ok(0)
        );
        assert_eq!(
            list.get_card_by_id(column_id, card_id).unwrap().get_place(),
            1
        );
        assert!(list.remove_card(column_id, card_id).is_some());
        assert!(list.get_card_by_id(column_id, card_id).is_none());
    }

    #[test]
    fn card_operations_preserve_card_errors() {
        let mut list = List::new(1, String::from("List"));
        let column_id = list.add_column("Column").unwrap();

        assert_eq!(list.add_card(column_id, "   "), Err(CardError::EmptyName));
        assert_eq!(
            list.rename_card(column_id, 0, "Name"),
            Err(CardError::CardNotFound)
        );
        assert_eq!(
            list.change_card_description(column_id, 0, "Description"),
            Err(CardError::CardNotFound)
        );
        assert_eq!(
            list.move_card_in_column(column_id, 0, 0),
            Err(CardError::CardNotFound)
        );
    }

    #[test]
    fn move_card_to_column_within_column_returns_invalid_place() {
        let mut list = List::new(1, String::from("List"));
        let column_id = list.add_column("Column").unwrap();
        let card_id = list.add_card(column_id, "Card").unwrap();

        assert_eq!(
            list.move_card_to_column(column_id, card_id, column_id, 1),
            Err(CardMoveError::InvalidCardPlace)
        );
    }
}
