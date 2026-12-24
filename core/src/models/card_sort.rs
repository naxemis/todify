// Copyright (c) 2026 naxemis
// AGPL 3.0

use chrono::NaiveDate;
use serde::{Deserialize, Serialize};
use std::cmp::Reverse;

use crate::models::card::Card;
use crate::models::property::{Property, PropertyKind};
use crate::models::property_value::{Priority, PropertyValue};

/// Which end of the values comes first.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
pub enum SortDirection {
    Ascending,
    Descending,
}

/// How the cards of a list are ordered on screen, in every column on its own.
///
/// It changes no card's place, so without it the manual order is back.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
pub struct CardSort {
    /// The ID of the property of the list to sort by.
    pub property_id: u16,
    pub direction: SortDirection,
}

impl CardSort {
    /// Orders `cards` by their values of `property`, which has to be the property that
    /// `property_id` names.
    ///
    /// Cards with equal keys keep the order they came in, in both directions.
    pub(crate) fn sort_cards(self, property: &Property, cards: &mut [&Card]) {
        let key = |card: &&Card| sort_key(property, card.get_value(self.property_id));

        // Both are stable. `Reverse` turns around the comparison of the keys and not the
        // sorted cards, which would turn around the ties too. The keys are cached,
        // because a text key is a new string.
        match self.direction {
            SortDirection::Ascending => cards.sort_by_cached_key(key),
            SortDirection::Descending => cards.sort_by_cached_key(|card| Reverse(key(card))),
        }
    }
}

/// What a card is compared by. The keys of one property are all of the same variant, so
/// the order between the variants never counts.
#[derive(PartialEq, Eq, PartialOrd, Ord)]
enum SortKey {
    Text(String),
    Number(i64),
    Date(NaiveDate),
    Priority(Priority),
    Bool(bool),
    /// The position of the option in the property.
    Choice(usize),
}

/// Returns the key of a card with `value` as its value of `property`.
///
/// `None` is smaller than every key, so a card without a key comes first when ascending
/// and last when descending. A card gets no key if it has no value, or if its value
/// does not fit the property, which only a hand-edited file can hold.
///
/// - Text is compared in lowercase by code points. The alphabet of a language is not
///   followed, so `ł` comes after `z`.
/// - Priorities are ordered from the lowest to the highest.
/// - A `Bool` property always gives a key: a card without a value counts as `false`.
/// - A choice is ordered by the position of its option in the property, not by the name
///   or the ID of the option. An option that the property does not have gives no key.
fn sort_key(property: &Property, value: Option<&PropertyValue>) -> Option<SortKey> {
    // Every kind is listed, so that a new one does not compile without a decision here.
    match property.get_kind() {
        PropertyKind::Text => match value {
            Some(PropertyValue::Text(text)) => Some(SortKey::Text(text.to_lowercase())),
            _ => None,
        },
        PropertyKind::Number => match value {
            Some(PropertyValue::Number(number)) => Some(SortKey::Number(*number)),
            _ => None,
        },
        PropertyKind::Date => match value {
            Some(PropertyValue::Date(date)) => Some(SortKey::Date(*date)),
            _ => None,
        },
        PropertyKind::Priority => match value {
            Some(PropertyValue::Priority(priority)) => Some(SortKey::Priority(*priority)),
            _ => None,
        },
        PropertyKind::Bool => Some(SortKey::Bool(matches!(
            value,
            Some(PropertyValue::Bool(true))
        ))),
        PropertyKind::Choice => match value {
            Some(PropertyValue::Choice(option_id)) => property
                .get_options()
                .iter()
                .position(|option| option.get_id() == *option_id)
                .map(SortKey::Choice),
            _ => None,
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::property::OptionDraft;

    fn property(kind: PropertyKind) -> Property {
        let options = match kind {
            PropertyKind::Choice => ["Open", "Done"]
                .map(|name| OptionDraft {
                    id: None,
                    name: name.to_owned(),
                })
                .to_vec(),
            PropertyKind::Text
            | PropertyKind::Number
            | PropertyKind::Date
            | PropertyKind::Priority
            | PropertyKind::Bool => Vec::new(),
        };

        Property::new(0, "Name", kind, &options).unwrap()
    }

    /// One card for each value, with its position in `values` as the ID and the place.
    fn cards(values: &[Option<PropertyValue>]) -> Vec<Card> {
        (0..)
            .zip(values)
            .map(|(id, value)| {
                let mut card = Card::new(id, String::from("Card"), id);
                card.set_value(0, value.clone());
                card
            })
            .collect()
    }

    /// The IDs of `cards` after sorting them by `property`.
    fn sorted_ids(property: &Property, direction: SortDirection, cards: &[Card]) -> Vec<u16> {
        let sort = CardSort {
            property_id: 0,
            direction,
        };
        let mut sorted: Vec<&Card> = cards.iter().collect();

        sort.sort_cards(property, &mut sorted);

        sorted.iter().map(|card| card.get_id()).collect()
    }

    fn text(text: &str) -> Option<PropertyValue> {
        Some(PropertyValue::Text(text.to_owned()))
    }

    fn date(date: &str) -> Option<PropertyValue> {
        PropertyValue::parse(PropertyKind::Date, date).unwrap()
    }

    #[test]
    fn every_kind_sorts_both_ways_with_no_value_as_the_smallest() {
        // The largest value, no value, and the smallest value.
        let cases = [
            (PropertyKind::Text, [text("b"), None, text("a")]),
            (
                PropertyKind::Number,
                [
                    Some(PropertyValue::Number(10)),
                    None,
                    Some(PropertyValue::Number(-2)),
                ],
            ),
            (
                PropertyKind::Date,
                [date("2027-01-01"), None, date("2026-12-31")],
            ),
            (
                PropertyKind::Priority,
                [
                    Some(PropertyValue::Priority(Priority::High)),
                    None,
                    Some(PropertyValue::Priority(Priority::Low)),
                ],
            ),
            (
                PropertyKind::Choice,
                [
                    Some(PropertyValue::Choice(1)),
                    None,
                    Some(PropertyValue::Choice(0)),
                ],
            ),
        ];

        for (kind, values) in cases {
            let property = property(kind);
            let cards = cards(&values);

            let ascending = sorted_ids(&property, SortDirection::Ascending, &cards);
            let descending = sorted_ids(&property, SortDirection::Descending, &cards);

            assert_eq!(ascending, vec![1, 2, 0], "{kind:?}");
            assert_eq!(descending, vec![0, 2, 1], "{kind:?}");
        }
    }

    #[test]
    fn priorities_sort_from_the_lowest_to_the_highest() {
        let cards = cards(
            &[Priority::High, Priority::Low, Priority::Medium]
                .map(|priority| Some(PropertyValue::Priority(priority))),
        );

        let ids = sorted_ids(
            &property(PropertyKind::Priority),
            SortDirection::Ascending,
            &cards,
        );

        assert_eq!(ids, vec![1, 2, 0]);
    }

    #[test]
    fn text_is_compared_in_lowercase_by_code_points() {
        let cards = cards(&[text("łuk"), text("Zebra"), text("ala"), text("Ala ma kota")]);

        let ids = sorted_ids(
            &property(PropertyKind::Text),
            SortDirection::Ascending,
            &cards,
        );

        assert_eq!(ids, vec![2, 3, 1, 0]);
    }

    #[test]
    fn a_box_without_a_value_counts_as_unchecked() {
        let property = property(PropertyKind::Bool);
        let cards = cards(&[
            Some(PropertyValue::Bool(true)),
            None,
            // Only a hand-edited file holds `false`.
            Some(PropertyValue::Bool(false)),
        ]);

        let ascending = sorted_ids(&property, SortDirection::Ascending, &cards);
        let descending = sorted_ids(&property, SortDirection::Descending, &cards);

        assert_eq!(ascending, vec![1, 2, 0]);
        assert_eq!(descending, vec![0, 1, 2]);
    }

    #[test]
    fn a_choice_follows_the_order_of_the_options() {
        let mut property = property(PropertyKind::Choice);
        let cards = cards(&[0, 1].map(|option_id| Some(PropertyValue::Choice(option_id))));
        let before = sorted_ids(&property, SortDirection::Ascending, &cards);
        let options = [(1, "Done"), (0, "Open")].map(|(id, name)| OptionDraft {
            id: Some(id),
            name: name.to_owned(),
        });

        property.update("Name", &options).unwrap();

        assert_eq!(before, vec![0, 1]);
        assert_eq!(
            sorted_ids(&property, SortDirection::Ascending, &cards),
            vec![1, 0]
        );
    }

    #[test]
    fn a_value_that_does_not_fit_the_property_sorts_as_no_value() {
        let cases = [
            // No option has the ID 9.
            (PropertyKind::Choice, PropertyValue::Choice(9)),
            (PropertyKind::Choice, PropertyValue::Number(1)),
            (PropertyKind::Text, PropertyValue::Number(1)),
            (PropertyKind::Number, PropertyValue::Choice(0)),
            (PropertyKind::Date, PropertyValue::Text(String::from("A"))),
            (PropertyKind::Priority, PropertyValue::Bool(true)),
        ];

        for (kind, value) in cases {
            let property = property(kind);

            let key = sort_key(&property, Some(&value));

            assert!(key.is_none(), "{kind:?} {value:?}");
        }
    }

    #[test]
    fn cards_with_equal_keys_keep_their_order_both_ways() {
        let value = Some(PropertyValue::Number(1));
        let cards = cards(&[value.clone(), None, value.clone(), None, value]);
        let property = property(PropertyKind::Number);

        let ascending = sorted_ids(&property, SortDirection::Ascending, &cards);
        let descending = sorted_ids(&property, SortDirection::Descending, &cards);

        assert_eq!(ascending, vec![1, 3, 0, 2, 4]);
        assert_eq!(descending, vec![0, 2, 4, 1, 3]);
    }
}
