// Copyright (c) 2026 naxemis
// AGPL 3.0

//! The sidebar, from `mockups/src/widgets/Sidebar.vue`: "Home", the lists and
//! "Settings".

use iced::widget::{button, column, container, mouse_area, rule, scrollable, text};
use iced::{Element, Length, alignment, padding};
use todify_core::managers::list_manager::ListManager;
use todify_core::models::list::List;

use crate::app::Message;
use crate::locale::texts;
use crate::style::{self, Palette};
use crate::widgets::button::{self as text_button, Variant};

/// The sidebar. It fills its parent, which sets its width.
pub(crate) fn view<'a>(
    palette: Palette,
    lists: &'a ListManager,
    selected_list: Option<u16>,
) -> Element<'a, Message> {
    let all_lists = lists.get_all();

    let rows: Element<'a, Message> = if all_lists.is_empty() {
        empty_row(palette)
    } else {
        column(
            all_lists
                .into_iter()
                .map(|list| row(palette, list, selected_list == Some(list.get_id()))),
        )
        .spacing(style::SIDEBAR_ITEM_GAP)
        .into()
    };

    let lists_area = scrollable(rows)
        .width(Length::Fill)
        .height(Length::Fill)
        .style(move |_theme, status| style::scrollable::standard(palette, status));

    let content = column![
        text_button::view(
            palette,
            Variant::Secondary,
            &texts().sidebar.home,
            true,
            Message::HomeOpened
        ),
        separator(palette),
        lists_area,
        separator(palette),
        text_button::view(
            palette,
            Variant::Secondary,
            &texts().sidebar.settings,
            true,
            Message::SettingsOpened
        ),
    ]
    .spacing(style::SIDEBAR_ITEM_GAP)
    .padding(style::SIDEBAR_PADDING);

    container(content)
        .width(Length::Fill)
        .height(Length::Fill)
        .style(move |_theme| style::container::sidebar(palette))
        .into()
}

/// One list: a click selects it, a right click opens its menu.
fn row<'a>(palette: Palette, list: &'a List, selected: bool) -> Element<'a, Message> {
    let name = text(list.get_name())
        .size(style::FONT_SIZE_BODY)
        .wrapping(text::Wrapping::None);

    // The clip is on the inner container, so a long name ends before the padding
    // of the row.
    let content = container(name)
        .width(Length::Fill)
        .height(Length::Fill)
        .align_y(alignment::Vertical::Center)
        .clip(true);

    let row = button(content)
        .width(Length::Fill)
        .height(style::ROW_HEIGHT)
        .padding(padding::horizontal(style::ROW_PADDING_X))
        .style(move |_theme, status| style::sidebar::row(palette, selected, status))
        .on_press(Message::ListSelected(list.get_id()));

    mouse_area(row)
        .on_right_press(Message::ListMenuOpened(list.get_id()))
        .into()
}

/// A row that cannot be clicked, shown when there are no lists.
fn empty_row<'a>(palette: Palette) -> Element<'a, Message> {
    let label = text(&texts().sidebar.empty)
        .size(style::FONT_SIZE_CAPTION)
        .style(move |_theme| style::text::secondary(palette));

    container(label)
        .width(Length::Fill)
        .height(style::ROW_HEIGHT)
        .padding(padding::horizontal(style::ROW_PADDING_X))
        .align_y(alignment::Vertical::Center)
        .into()
}

/// The line between Home, the lists and Settings.
fn separator<'a>(palette: Palette) -> Element<'a, Message> {
    rule::horizontal(style::BORDER_WIDTH)
        .style(move |_theme| style::sidebar::separator(palette))
        .into()
}
