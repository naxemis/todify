// Copyright (c) 2026 naxemis
// AGPL 3.0

//! The dialog that asks what to do with unsaved changes before closing, from
//! `mockups/src/overlays/UnsavedChangesDialog.vue`.

use iced::widget::text;
use iced::{Element, Length};

use crate::overlays::dialog;
use crate::style::{self, Palette};
use crate::widgets::button::Variant;

/// The dialog on its backdrop. With `save_failed` it says that the lists could
/// not be saved, otherwise that they are not saved yet.
///
/// The buttons are "Cancel", which emits `on_cancel`, "Quit", which emits
/// `on_discard`, and "Save and close", which emits `on_save`. With
/// `save_failed` the last one says "Try again" and does the same. The result
/// is meant to be a layer of a `stack` that covers the whole window.
pub(crate) fn view<'a, Message: Clone + 'a>(
    palette: Palette,
    save_failed: bool,
    on_cancel: Message,
    on_discard: Message,
    on_save: Message,
) -> Element<'a, Message> {
    let (title, message, save_label) = if save_failed {
        (
            "Could not save lists",
            "Your changes are still here. Try again, or quit without saving them.",
            "Try again",
        )
    } else {
        (
            "Unsaved changes",
            "Your changes are not saved. If you quit now, they will be lost.",
            "Save and close",
        )
    };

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
            ("Quit", Variant::Danger, on_discard),
            (save_label, Variant::Primary, on_save),
        ],
    );

    dialog::layer(palette, frame)
}
