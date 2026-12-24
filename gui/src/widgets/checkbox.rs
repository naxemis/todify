// Copyright (c) 2026 naxemis
// AGPL 3.0

//! The checkbox, from `mockups/src/widgets/Checkbox.vue`: a box with its label to
//! the right of it.

use iced::Element;
use iced::widget::{checkbox, text};

use crate::style::{self, Palette};

/// A box, checked or not, and `label`. A click on either of them emits
/// `on_toggle` with the new state; a click beside them does nothing. A long label
/// wraps.
pub(crate) fn view<'a, Message: 'a>(
    palette: Palette,
    label: &'a str,
    checked: bool,
    on_toggle: impl Fn(bool) -> Message + 'a,
) -> Element<'a, Message> {
    // The width stays `Shrink`, so only the box and the label take clicks.
    checkbox(checked)
        .label(label)
        .on_toggle(on_toggle)
        .size(style::CHECKBOX_SIZE)
        .spacing(style::CHECKBOX_GAP)
        .text_size(style::FONT_SIZE_BODY)
        .text_line_height(text::LineHeight::Relative(style::LINE_HEIGHT))
        .text_wrapping(text::Wrapping::WordOrGlyph)
        .style(move |_theme, status| style::checkbox::standard(palette, status))
        .into()
}
