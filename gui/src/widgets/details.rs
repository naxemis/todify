// Copyright (c) 2026 naxemis
// AGPL 3.0

//! A technical detail hidden behind a text switch, from
//! `mockups/src/widgets/Details.vue`. It does not keep whether it is open: the
//! caller does.

use iced::Element;
use iced::widget::{column, text};

use crate::locale::texts;
use crate::style::{self, Palette};
use crate::widgets::button;

/// The "More details" or "Hide details" switch and, when `expanded`, the
/// `detail` under it. A click on the switch emits `on_toggle`.
///
/// An empty `detail` is the caller's case: it does not call this at all.
pub(crate) fn view<'a, Message: Clone + 'a>(
    palette: Palette,
    detail: String,
    expanded: bool,
    on_toggle: Message,
) -> Element<'a, Message> {
    let labels = &texts().details;
    let label = if expanded { &labels.hide } else { &labels.more };

    // Nothing here is `Fill`, so the column stays `Shrink`: a toast takes its
    // width from its widest child that is not `Fill`, and the detail counts.
    let mut content =
        column![button::compact(palette, label, on_toggle)].spacing(style::DETAILS_GAP);

    if expanded {
        // `WordOrGlyph`: a path has no spaces, so it breaks between glyphs.
        content = content.push(
            text(detail)
                .size(style::FONT_SIZE_CAPTION)
                .wrapping(text::Wrapping::WordOrGlyph)
                .style(move |_theme| style::text::secondary(palette)),
        );
    }

    content.into()
}
