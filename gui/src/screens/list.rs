// Copyright (c) 2026 naxemis
// AGPL 3.0

//! The List screen, from `mockups/src/screens/List.vue`: the name of the
//! selected list above its board.

use iced::widget::{column, container, text};
use iced::{Element, Length, padding};
use todify_core::managers::list_manager::ListManager;
use todify_core::models::list::List;

use crate::app::{Drag, Message};
use crate::screens::sidebar_layout;
use crate::style::{self, Palette};
use crate::widgets::table;

/// The selected list, or an empty state when nothing is selected or the id
/// matches no list.
pub(crate) fn view<'a>(
    palette: Palette,
    lists: &'a ListManager,
    selected_list: Option<u16>,
    drag: Option<&Drag>,
) -> Element<'a, Message> {
    let content = match selected_list.and_then(|id| lists.get_by_id(id)) {
        Some(list) => list_content(palette, list, drag),
        None => empty_state(palette),
    };

    sidebar_layout(palette, lists, selected_list, content)
}

/// The header with the list name and, under it, the board. There is no spacing
/// between them: the gap comes from the top padding of the table.
fn list_content<'a>(palette: Palette, list: &'a List, drag: Option<&Drag>) -> Element<'a, Message> {
    column![header(list), table::view(palette, list, drag)].into()
}

/// The list name on one line, clipped without an ellipsis. The bottom padding is
/// missing on purpose, see `list_content`.
fn header<'a>(list: &'a List) -> Element<'a, Message> {
    let name = text(list.get_name())
        .size(style::FONT_SIZE_SCREEN_TITLE)
        .font(style::FONT_SEMIBOLD)
        .wrapping(text::Wrapping::None);

    // The clip is on the inner container, so a long name ends before the padding.
    let clipped = container(name).width(Length::Fill).clip(true);

    // The "Read-only" label goes to the right of the name here (Full Release,
    // app/mode).

    container(clipped)
        .padding(
            padding::top(style::WINDOW_PADDING)
                .left(style::WINDOW_PADDING)
                .right(style::WINDOW_PADDING),
        )
        .into()
}

/// Shown when no list is selected.
fn empty_state<'a>(palette: Palette) -> Element<'a, Message> {
    let hint = text("Select a list from the sidebar")
        .size(style::FONT_SIZE_CAPTION)
        .style(move |_theme| style::text::secondary(palette));

    container(hint).center(Length::Fill).into()
}
