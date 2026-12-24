// Copyright (c) 2026 naxemis
// AGPL 3.0

//! The Welcome screen, from `mockups/src/screens/Welcome.vue`: the title, a
//! tagline and, under them, the action area, all centered. It has no sidebar.
//! The action area holds the caption "Loading lists…" or, once the lists are
//! loaded, the "Open lists" button.

use iced::widget::{column, container, text};
use iced::{Element, Length, alignment};

use crate::app::Message;
use crate::locale::texts;
use crate::style::{self, Palette};
use crate::widgets::button::{self, Variant};

/// The whole screen. With `loading` the action area shows the caption, without
/// it the button, which emits [`Message::HomeOpened`]. The area has a fixed
/// height, so the title and the tagline do not move between the two.
pub(crate) fn view<'a>(palette: Palette, loading: bool) -> Element<'a, Message> {
    // Each text is centered too: a wrapped line would stick to the left.
    let title = text(&texts().app_name)
        .size(style::FONT_SIZE_SCREEN_TITLE)
        .font(style::FONT_SEMIBOLD)
        .align_x(alignment::Horizontal::Center);

    let tagline = text(&texts().welcome.tagline)
        .size(style::FONT_SIZE_BODY)
        .align_x(alignment::Horizontal::Center)
        .style(move |_theme| style::text::secondary(palette));

    let action_content: Element<'a, Message> = if loading {
        text(&texts().welcome.loading)
            .size(style::FONT_SIZE_CAPTION)
            .align_x(alignment::Horizontal::Center)
            .style(move |_theme| style::text::secondary(palette))
            .into()
    } else {
        button::view(
            palette,
            Variant::Primary,
            &texts().welcome.open_lists,
            false,
            Message::HomeOpened,
        )
    };
    let action = container(action_content).center_y(style::ROW_HEIGHT);

    let content = column![title, tagline, action]
        .spacing(style::DIALOG_GAP)
        .align_x(alignment::Horizontal::Center);

    container(content).center(Length::Fill).into()
}
