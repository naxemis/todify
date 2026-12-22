// Copyright (c) 2026 naxemis
// AGPL 3.0

//! The dialog that says what failed and offers what to do next, from
//! `mockups/src/overlays/ErrorDialog.vue`. It does not know what went wrong or
//! what each choice means.

use iced::widget::{column, text};
use iced::{Element, Length};

use crate::overlays::dialog;
use crate::style::{self, Palette};
use crate::widgets::button::Variant;
use crate::widgets::details;

/// The dialog with `title`, `message` and the optional technical `detail` on
/// its backdrop.
///
/// The `detail` is hidden behind the switch of [`details::view`]: it shows only
/// when `expanded`, and the switch emits `on_toggle`. Without a `detail` there
/// is no switch.
///
/// Each button is `(label, variant, message)`, as in [`dialog::view`], and the
/// order is kept. The result is meant to be a layer of a `stack` that covers
/// the whole window.
pub(crate) fn view<'a, Message: Clone + 'a>(
    palette: Palette,
    title: &'a str,
    message: &'a str,
    detail: Option<String>,
    expanded: bool,
    on_toggle: Message,
    buttons: impl IntoIterator<Item = (&'a str, Variant, Message)>,
) -> Element<'a, Message> {
    // `WordOrGlyph`: a path has no spaces, so it breaks between glyphs.
    let message = text(message)
        .size(style::FONT_SIZE_BODY)
        .wrapping(text::Wrapping::WordOrGlyph)
        .width(Length::Fill);

    let mut content = column![message].spacing(style::DIALOG_GAP);

    // Pushed only when present, so no empty gap is left under the message.
    if let Some(detail) = detail {
        content = content.push(details::view(palette, detail, expanded, on_toggle));
    }

    let frame = dialog::view(palette, title, content.into(), buttons);

    dialog::layer(palette, frame)
}
