// Copyright (c) 2026 naxemis
// AGPL 3.0

//! The dialog that asks what to do with names that are already in use, from
//! `mockups/src/overlays/ImportConflictDialog.vue`.

use iced::widget::text;
use iced::{Element, Length};

use crate::overlays::dialog;
use crate::style::{self, Palette};
use crate::widgets::button::Variant;

/// The dialog on its backdrop, about the conflicting `names`, each of them
/// once. With one name the message quotes it, with more it gives their number.
/// The caller passes at least one.
///
/// The buttons are "Cancel", which emits `on_cancel`, "Replace", which emits
/// `on_replace`, and "Keep both", which emits `on_keep_both`. The result is
/// meant to be a layer of a `stack` that covers the whole window.
pub(crate) fn view<'a, Message: Clone + 'a>(
    palette: Palette,
    names: &[&str],
    on_cancel: Message,
    on_replace: Message,
    on_keep_both: Message,
) -> Element<'a, Message> {
    let (title, message) = title_and_message(names);

    // `WordOrGlyph`, so a long name without spaces wraps too.
    let message = text(message)
        .size(style::FONT_SIZE_BODY)
        .wrapping(text::Wrapping::WordOrGlyph)
        .width(Length::Fill);

    let frame = dialog::view(
        palette,
        title,
        message.into(),
        [
            ("Cancel", Variant::Secondary, on_cancel),
            ("Replace", Variant::Danger, on_replace),
            ("Keep both", Variant::Primary, on_keep_both),
        ],
    );

    dialog::layer(palette, frame)
}

/// The title and the message of the dialog about `names`.
fn title_and_message(names: &[&str]) -> (&'static str, String) {
    match names {
        [name] => (
            "List already exists",
            format!(
                "“{name}” already exists. Replace it with the imported list, or keep both. \
                 Replacing cannot be undone."
            ),
        ),
        _ => (
            "Lists already exist",
            format!(
                "{} names in the file are already used by your lists. Replace the existing \
                 lists, or keep both. Replacing cannot be undone.",
                names.len()
            ),
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_name_is_quoted() {
        let (title, message) = title_and_message(&["Home"]);

        assert_eq!(title, "List already exists");
        assert_eq!(
            message,
            "“Home” already exists. Replace it with the imported list, or keep both. \
             Replacing cannot be undone."
        );
    }

    #[test]
    fn more_names_are_counted() {
        let (title, message) = title_and_message(&["Home", "Work"]);

        assert_eq!(title, "Lists already exist");
        assert_eq!(
            message,
            "2 names in the file are already used by your lists. Replace the existing \
             lists, or keep both. Replacing cannot be undone."
        );
    }
}
