// Copyright (c) 2026 naxemis
// AGPL 3.0

/// Errors that can occur while managing the properties of a list.
#[derive(Debug, PartialEq, Eq)]
pub enum PropertyError {
    /// The requested property does not exist.
    PropertyNotFound,
    /// A property name is empty after trimming whitespace.
    EmptyName,
    /// An option name is empty after trimming whitespace.
    EmptyOptionName,
    /// A choice property was given no options.
    NoOptions,
    /// A property of another kind than choice was given options.
    UnexpectedOptions,
    /// The property has no option with the given ID.
    UnknownOptionId,
    /// The same option ID was given more than once.
    DuplicateOptionId,
    /// No more property IDs are available.
    PropertyIdLimitReached,
    /// No more option IDs are available in the property.
    OptionIdLimitReached,
    /// The value, or the text it is read from, does not fit the kind of the property.
    WrongKind,
    /// The text is not a whole number.
    InvalidNumber,
    /// The text is not an existing day written as `YYYY-MM-DD`.
    InvalidDate,
    /// The card that should get a value does not exist.
    CardNotFound,
}
