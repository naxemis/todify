// Copyright (c) 2026 naxemis
// AGPL 3.0

//! A placeholder for the Settings screen: only the header of
//! `mockups/src/screens/Settings.vue`.

use iced::widget::{column, container, row, text};
use iced::{Element, Length, alignment};

use crate::app::Message;
use crate::style::{self, Palette};
use crate::widgets::button::{self, Variant};

/// The header with "← Back" and the title. This screen has no sidebar.
pub(crate) fn view<'a>(palette: Palette) -> Element<'a, Message> {
    let title = text("Settings")
        .size(style::FONT_SIZE_SCREEN_TITLE)
        .font(style::FONT_SEMIBOLD);

    let header = row![
        button::view(
            palette,
            Variant::Secondary,
            "← Back",
            false,
            Message::HomeOpened
        ),
        title,
    ]
    .spacing(style::BUTTON_GAP)
    .align_y(alignment::Vertical::Center);

    container(column![header].spacing(style::SCREEN_HEADER_GAP))
        .width(Length::Fill)
        .height(Length::Fill)
        .padding(style::WINDOW_PADDING)
        .into()
}
