// Copyright (c) 2026 naxemis
// AGPL 3.0

//! The List screen, from `mockups/src/screens/List.vue`: the name of the
//! selected list above its board. To the right of the name are "Sort", only for
//! a list with properties, and "Properties". In read-only mode the "Read-only"
//! label stands there instead, and the board has no add buttons.

use iced::widget::{column, container, row, text};
use iced::{Element, Length, alignment, padding};
use todify_core::managers::list_manager::ListManager;
use todify_core::models::card_sort::{CardSort, SortDirection};
use todify_core::models::list::List;

use crate::app::{Drag, Message};
use crate::locale::texts;
use crate::screens::{read_only_label, sidebar_layout};
use crate::style::{self, Palette};
use crate::widgets::{button, table};

/// The selected list, or an empty state when nothing is selected or the id
/// matches no list. The empty state looks the same with `read_only`.
pub(crate) fn view<'a>(
    palette: Palette,
    lists: &'a ListManager,
    selected_list: Option<u16>,
    drag: Option<&Drag>,
    read_only: bool,
) -> Element<'a, Message> {
    let content = match selected_list.and_then(|id| lists.get_by_id(id)) {
        Some(list) => list_content(palette, list, drag, read_only),
        None => empty_state(palette),
    };

    sidebar_layout(palette, lists, selected_list, content)
}

/// The header with the list name and, under it, the board. There is no spacing
/// between them: the gap comes from the top padding of the table.
fn list_content<'a>(
    palette: Palette,
    list: &'a List,
    drag: Option<&Drag>,
    read_only: bool,
) -> Element<'a, Message> {
    column![
        header(palette, list, read_only),
        table::view(palette, list, drag, read_only)
    ]
    .into()
}

/// The list name on one line, clipped without an ellipsis, before the buttons of
/// the list or, with `read_only`, before the "Read-only" label. The bottom
/// padding is missing on purpose, see `list_content`.
fn header<'a>(palette: Palette, list: &'a List, read_only: bool) -> Element<'a, Message> {
    let name = text(list.get_name())
        .size(style::FONT_SIZE_SCREEN_TITLE)
        .font(style::FONT_SEMIBOLD)
        .wrapping(text::Wrapping::None);

    // The clip is on the inner container, so a long name ends before the padding.
    let clipped = container(name).width(Length::Fill).clip(true);

    let mut line = row![clipped]
        .spacing(style::SCREEN_HEADER_ITEM_GAP)
        .align_y(alignment::Vertical::Center);

    if read_only {
        line = line.push(read_only_label(palette));
    } else {
        // Compact, so they do not make the header taller than the name. A list
        // without properties has nothing to sort by.
        if !list.get_all_properties().is_empty() {
            line = line.push(button::compact(
                palette,
                sort_label(list.get_card_sort()),
                Message::SortRequested(list.get_id()),
            ));
        }

        line = line.push(button::compact(
            palette,
            &texts().list.properties,
            Message::PropertiesRequested(list.get_id()),
        ));
    }

    container(line)
        .padding(
            padding::top(style::WINDOW_PADDING)
                .left(style::WINDOW_PADDING)
                .right(style::WINDOW_PADDING),
        )
        .into()
}

/// The label of the sort button. It has no property name, which can be long.
fn sort_label(sort: Option<CardSort>) -> &'static str {
    let labels = &texts().list;

    match sort.map(|sort| sort.direction) {
        None => &labels.sort,
        Some(SortDirection::Ascending) => &labels.sorted_ascending,
        Some(SortDirection::Descending) => &labels.sorted_descending,
    }
}

/// Shown when no list is selected.
fn empty_state<'a>(palette: Palette) -> Element<'a, Message> {
    let hint = text(&texts().list.empty)
        .size(style::FONT_SIZE_CAPTION)
        .style(move |_theme| style::text::secondary(palette));

    container(hint).center(Length::Fill).into()
}
