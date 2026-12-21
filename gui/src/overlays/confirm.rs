// Copyright (c) 2026 naxemis
// AGPL 3.0

//! The dialog that asks to confirm or cancel one action, from
//! `mockups/src/overlays/ConfirmDialog.vue`. It does not know what it confirms.

use iced::widget::text;
use iced::{Element, Length};

use crate::overlays::dialog;
use crate::style::{self, Palette};
use crate::widgets::button::Variant;

/// The dialog with `title` and `message` on its backdrop.
///
/// The buttons are "Cancel", which emits `on_cancel`, and `confirm_label`,
/// which emits `on_confirm`. With `danger` the confirm button is the danger
/// variant. The result is meant to be a layer of a `stack` that covers the
/// whole window.
// Remove the allow once the dialog is wired up in stage 3.
#[allow(dead_code)]
pub(crate) fn view<'a, Message: Clone + 'a>(
    palette: Palette,
    title: &'a str,
    message: impl text::IntoFragment<'a>,
    confirm_label: &'a str,
    danger: bool,
    on_confirm: Message,
    on_cancel: Message,
) -> Element<'a, Message> {
    // `WordOrGlyph`: a long list name breaks between glyphs.
    let message = text(message)
        .size(style::FONT_SIZE_BODY)
        .wrapping(text::Wrapping::WordOrGlyph)
        .width(Length::Fill);

    let confirm_variant = if danger {
        Variant::Danger
    } else {
        Variant::Primary
    };

    let frame = dialog::view(
        palette,
        title,
        message.into(),
        [
            ("Cancel", Variant::Secondary, on_cancel),
            (confirm_label, confirm_variant, on_confirm),
        ],
    );

    dialog::layer(palette, frame)
}
