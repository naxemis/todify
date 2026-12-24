// Copyright (c) 2026 naxemis
// AGPL 3.0

//! The dialog that asks what to do with unsaved changes before closing, from
//! `mockups/src/overlays/UnsavedChangesDialog.vue`.

use iced::widget::text;
use iced::{Element, Length};

use crate::locale::texts;
use crate::overlays::dialog;
use crate::style::{self, Palette};
use crate::widgets::button::Variant;

/// The dialog on its backdrop. With `save_failed` it says that the lists could
/// not be saved, otherwise that they are not saved yet.
///
/// The buttons are "Cancel", which emits `on_cancel`, "Quit", which emits
/// `on_discard`, and "Save and close", which emits `on_save`. With
/// `save_failed` the last one says "Retry" and does the same. The result
/// is meant to be a layer of a `stack` that covers the whole window.
pub(crate) fn view<'a, Message: Clone + 'a>(
    palette: Palette,
    save_failed: bool,
    on_cancel: Message,
    on_discard: Message,
    on_save: Message,
) -> Element<'a, Message> {
    let catalog = texts();
    let actions = &catalog.actions;
    let (notice, save_label) = if save_failed {
        (&catalog.unsaved_changes.save_failed, &actions.retry)
    } else {
        (&catalog.unsaved_changes.not_saved, &actions.save_and_close)
    };

    let message = text(&notice.message)
        .size(style::FONT_SIZE_BODY)
        .wrapping(text::Wrapping::WordOrGlyph)
        .width(Length::Fill);

    let frame = dialog::view(
        palette,
        &notice.title,
        message.into(),
        [
            (actions.cancel.as_str(), Variant::Secondary, on_cancel),
            (actions.quit.as_str(), Variant::Danger, on_discard),
            (save_label.as_str(), Variant::Primary, on_save),
        ],
    );

    dialog::layer(palette, frame)
}
