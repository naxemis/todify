// Copyright (c) 2026 naxemis
// AGPL 3.0

//! The box shared by every dialog, from `mockups/src/overlays/Dialog.vue`. It
//! does not know what it controls: the content comes from the caller, and so
//! does the meaning of every button.

use iced::widget::{column, container, opaque, row, scrollable, text};
use iced::{Element, Length};

use crate::style::{self, Palette};
use crate::widgets::button::{self, Variant};

/// The dialog box: the `title`, the `content` and a row of `buttons`.
///
/// Content taller than [`style::DIALOG_BODY_MAX_HEIGHT`] scrolls; the title and
/// the buttons stay in place.
///
/// Each button is `(label, variant, message)`. The row is aligned to the right
/// and keeps the given order; the box does not reorder it. The result is a box
/// only: put it on a [`layer`] to show it over the window.
pub(crate) fn view<'a, Message: Clone + 'a>(
    palette: Palette,
    title: &'a str,
    content: Element<'a, Message>,
    buttons: impl IntoIterator<Item = (&'a str, Variant, Message)>,
) -> Element<'a, Message> {
    // `WordOrGlyph`: like `overflow-wrap: anywhere`, a word longer than the
    // line breaks between glyphs instead of sticking out of the box.
    let title = text(title)
        .size(style::FONT_SIZE_DIALOG_TITLE)
        .font(style::FONT_SEMIBOLD)
        .wrapping(text::Wrapping::WordOrGlyph)
        .width(Length::Fill);

    let buttons = row(buttons
        .into_iter()
        .map(|(label, variant, message)| button::view(palette, variant, label, false, message)))
    .spacing(style::BUTTON_GAP);

    // An embedded scrollbar takes its own room beside the content, only while
    // there is something to scroll, so it never covers a field.
    let scrollbar = scrollable::Scrollbar::new().spacing(0.0);
    let content = scrollable(content)
        .direction(scrollable::Direction::Vertical(scrollbar))
        .width(Length::Fill)
        .style(move |_theme, status| style::scrollable::standard(palette, status));
    let content = container(content).max_height(style::DIALOG_BODY_MAX_HEIGHT);

    let body = column![title, content, container(buttons).align_right(Length::Fill)]
        .spacing(style::DIALOG_GAP)
        .width(Length::Fill);

    // The CSS box of the mockup counts the border outside the padding.
    container(body)
        .width(style::DIALOG_WIDTH)
        .padding(style::DIALOG_PADDING + style::BORDER_WIDTH)
        .style(move |_theme| style::container::dialog(palette))
        .into()
}

/// The `dialog` centered on a backdrop that covers the whole window.
///
/// A click on the backdrop emits nothing. The result is meant to be a layer of
/// a `stack` that covers the whole window.
pub(crate) fn layer<'a, Message: 'a>(
    palette: Palette,
    dialog: Element<'a, Message>,
) -> Element<'a, Message> {
    let backdrop = container(dialog)
        .center(Length::Fill)
        .style(move |_theme| style::container::backdrop(palette));

    // `opaque` stops every mouse event at this layer, so the screens below
    // never see a click, and a click on the backdrop does nothing.
    opaque(backdrop)
}
