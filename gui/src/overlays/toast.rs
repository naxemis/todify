// Copyright (c) 2026 naxemis
// AGPL 3.0

//! The toast, a short warning that needs no decision, from
//! `mockups/src/overlays/Toast.vue`. It does not know what it warns about.

use iced::widget::{column, container, opaque, row, text};
use iced::{Element, Length};

use crate::style::{self, Palette};
use crate::widgets::button;

/// The toast with `title` and `message` in the bottom right corner. Its "×"
/// emits `on_dismiss`.
///
/// The box is as wide as the message, up to the maximum width, and the title
/// row follows it. So a title wider than the message wraps too early; every
/// message of the app is longer than its title.
///
/// The result is meant to be a layer of a `stack` that covers the whole window.
/// Only the box takes mouse events: a click beside it reaches the layers below.
pub(crate) fn view<'a, Message: Clone + 'a>(
    palette: Palette,
    title: &'a str,
    message: String,
    on_dismiss: Message,
) -> Element<'a, Message> {
    // `WordOrGlyph`: a path without spaces breaks between glyphs.
    let title = text(title)
        .size(style::FONT_SIZE_BODY)
        .font(style::FONT_SEMIBOLD)
        .wrapping(text::Wrapping::WordOrGlyph)
        .width(Length::Fill)
        .style(move |_theme| style::text::toast_title(palette));

    let message = text(message)
        .size(style::FONT_SIZE_BODY)
        .wrapping(text::Wrapping::WordOrGlyph)
        .style(move |_theme| style::text::secondary(palette));

    let header =
        row![title, button::compact(palette, "×", on_dismiss)].spacing(style::TOAST_CLOSE_GAP);

    // `Shrink` must be explicit: else the container takes the `Fill` of the
    // title and the box gets the maximum width. The CSS box of the mockup
    // counts the border outside the padding.
    let frame = container(column![header, message].spacing(style::TOAST_GAP))
        .width(Length::Shrink)
        .max_width(style::TOAST_MAX_WIDTH)
        .padding(style::TOAST_PADDING + style::BORDER_WIDTH)
        .style(move |_theme| style::container::toast(palette));

    container(opaque(frame))
        .align_right(Length::Fill)
        .align_bottom(Length::Fill)
        .padding(style::TOAST_OFFSET)
        .into()
}
