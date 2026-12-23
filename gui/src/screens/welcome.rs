// Copyright (c) 2026 naxemis
// AGPL 3.0

//! The Welcome screen, from `mockups/src/screens/Welcome.vue`: the title, a
//! tagline and, under them, the action area, all centered. It has no sidebar.
//! The action area holds the caption "Loading lists…".

use iced::widget::{column, container, text};
use iced::{Element, Length, alignment};

use crate::app::Message;
use crate::style::{self, Palette};

/// The whole screen. The action area has a fixed height, so the title and the
/// tagline stay in place whatever it holds.
pub(crate) fn view<'a>(palette: Palette) -> Element<'a, Message> {
    // Each text is centered too: a wrapped line would stick to the left.
    let title = text("Todify")
        .size(style::FONT_SIZE_SCREEN_TITLE)
        .font(style::FONT_SEMIBOLD)
        .align_x(alignment::Horizontal::Center);

    let tagline = text("Lists, columns and cards, saved on your computer.")
        .size(style::FONT_SIZE_BODY)
        .align_x(alignment::Horizontal::Center)
        .style(move |_theme| style::text::secondary(palette));

    let loading = text("Loading lists…")
        .size(style::FONT_SIZE_CAPTION)
        .align_x(alignment::Horizontal::Center)
        .style(move |_theme| style::text::secondary(palette));
    let action = container(loading).center_y(style::ROW_HEIGHT);

    let content = column![title, tagline, action]
        .spacing(style::DIALOG_GAP)
        .align_x(alignment::Horizontal::Center);

    container(content).center(Length::Fill).into()
}
