// Copyright (c) 2026 naxemis
// AGPL 3.0

use chrono::NaiveDate;
use serde::{Deserialize, Serialize};

use crate::errors::property_error::PropertyError;
use crate::models::property::PropertyKind;

/// How urgent a card is, declared from the lowest to the highest.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
pub enum Priority {
    Low,
    Medium,
    High,
}

// Full Release (card-sorting): comparing values is added there. The order of the
// priorities and of a property's options is already their sorting order. A card
// without a value of a `Bool` property has to sort there as `false`.
/// The value of one property on one card. A card without a value has no entry at all.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub enum PropertyValue {
    Text(String),
    Number(i64),
    Date(NaiveDate),
    Priority(Priority),
    /// A card only ever holds `true`: `List::set_card_value` stores `false` as no value.
    Bool(bool),
    /// The ID of one of the property's options.
    Choice(u16),
}

impl PropertyValue {
    /// Reads the value of a text, number, or date property from what the user typed.
    ///
    /// Leading and trailing whitespace is removed from `input`. Returns `Ok(None)` if
    /// nothing is left, because an empty field means no value.
    ///
    /// Returns [`PropertyError::InvalidNumber`] if a number is not a whole number that
    /// fits in `i64`, [`PropertyError::InvalidDate`] if a date is not an existing day
    /// written as `YYYY-MM-DD`, or [`PropertyError::WrongKind`] for the kinds whose
    /// values are not typed.
    pub fn parse(kind: PropertyKind, input: &str) -> Result<Option<Self>, PropertyError> {
        let input = input.trim();
        if input.is_empty() {
            return Ok(None);
        }

        let value = match kind {
            PropertyKind::Text => Self::Text(input.to_owned()),
            PropertyKind::Number => {
                Self::Number(input.parse().map_err(|_| PropertyError::InvalidNumber)?)
            }
            PropertyKind::Date => Self::Date(parse_date(input)?),
            PropertyKind::Priority | PropertyKind::Bool | PropertyKind::Choice => {
                return Err(PropertyError::WrongKind);
            }
        };

        Ok(Some(value))
    }
}

/// Reads a date written as exactly `YYYY-MM-DD`.
fn parse_date(input: &str) -> Result<NaiveDate, PropertyError> {
    NaiveDate::parse_from_str(input, "%Y-%m-%d")
        .ok()
        // `chrono` also reads `2026-1-5`, so only a date that it writes back the same
        // way counts. The length rules out years that do not have four digits.
        .filter(|date| input.len() == 10 && date.to_string() == input)
        .ok_or(PropertyError::InvalidDate)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_text() {
        let result = PropertyValue::parse(PropertyKind::Text, "  Notes  ");

        assert_eq!(result, Ok(Some(PropertyValue::Text(String::from("Notes")))));
    }

    #[test]
    fn parse_number() {
        let result = PropertyValue::parse(PropertyKind::Number, " -12 ");

        assert_eq!(result, Ok(Some(PropertyValue::Number(-12))));
    }

    #[test]
    fn parse_date_of_a_leap_day() {
        let result = PropertyValue::parse(PropertyKind::Date, " 2028-02-29 ");

        let day = NaiveDate::from_ymd_opt(2028, 2, 29).unwrap();
        assert_eq!(result, Ok(Some(PropertyValue::Date(day))));
    }

    #[test]
    fn parse_empty_input() {
        for kind in [PropertyKind::Text, PropertyKind::Number, PropertyKind::Date] {
            assert_eq!(PropertyValue::parse(kind, "   "), Ok(None));
        }
    }

    #[test]
    fn parse_invalid_numbers() {
        // The last one is one more than `i64::MAX`.
        for input in ["1.5", "1 000", "ten", "9223372036854775808"] {
            let result = PropertyValue::parse(PropertyKind::Number, input);

            assert_eq!(result, Err(PropertyError::InvalidNumber), "{input}");
        }
    }

    #[test]
    fn parse_invalid_dates() {
        let inputs = [
            "2026-02-30",
            "2026-1-5",
            "05-01-2026",
            "2026/01/05",
            "+10000-01-01",
            "tomorrow",
        ];

        for input in inputs {
            let result = PropertyValue::parse(PropertyKind::Date, input);

            assert_eq!(result, Err(PropertyError::InvalidDate), "{input}");
        }
    }

    #[test]
    fn parse_a_kind_that_is_not_typed() {
        for kind in [
            PropertyKind::Priority,
            PropertyKind::Bool,
            PropertyKind::Choice,
        ] {
            let result = PropertyValue::parse(kind, "High");

            assert_eq!(result, Err(PropertyError::WrongKind));
        }
    }
}
