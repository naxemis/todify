// Copyright (c) 2026 naxemis
// AGPL 3.0

//! The Home screen, from `mockups/src/screens/Home.vue`.

use iced::widget::{column, container, row, text};
use iced::{Element, Length, alignment};
use todify_core::managers::list_manager::ListManager;

use crate::app::Message;
use crate::screens::{read_only_label, sidebar_layout};
use crate::style::{self, Palette};
use crate::widgets::button::{self, Variant};

/// The header and, under it, the hint or the empty state. While there are lists,
/// the header has "Import", "Export all" and "New list"; without lists "Import"
/// is in the empty state instead. Naming a list happens in the list name dialog,
/// not here. With `read_only` nothing offers an edit: "Import" and "New list"
/// are gone, "Export all" stays and the "Read-only" label follows it, also
/// without lists.
pub(crate) fn view<'a>(
    palette: Palette,
    lists: &'a ListManager,
    read_only: bool,
) -> Element<'a, Message> {
    let has_lists = !lists.get_all().is_empty();

    let title = text("Lists")
        .size(style::FONT_SIZE_SCREEN_TITLE)
        .font(style::FONT_SEMIBOLD)
        .width(Length::Fill);

    let mut header = row![title]
        .spacing(style::SCREEN_HEADER_ITEM_GAP)
        .align_y(alignment::Vertical::Center);

    if has_lists && !read_only {
        header = header.push(import_button(palette));
    }

    if has_lists {
        let export_all = button::view(
            palette,
            Variant::Secondary,
            "Export all",
            false,
            Message::ExportAllRequested,
        );
        header = header.push(export_all);
    }

    if has_lists && !read_only {
        let new_list = button::view(
            palette,
            Variant::Primary,
            "New list",
            false,
            Message::CreateListRequested,
        );
        header = header.push(new_list);
    }

    if read_only {
        header = header.push(read_only_label(palette));
    }

    let block = if has_lists {
        hint(palette, lists)
    } else {
        empty_state(palette, read_only)
    };

    let content = column![header, container(block).center(Length::Fill)]
        .spacing(style::SCREEN_HEADER_GAP)
        .padding(style::WINDOW_PADDING);

    // Home is not a list, so nothing is selected.
    sidebar_layout(palette, lists, None, content)
}

/// Tells the user to pick a list, with a summary of all lists, and that a right
/// click on a list opens its options.
fn hint<'a>(palette: Palette, lists: &ListManager) -> Element<'a, Message> {
    let hint = text("Select a list in the sidebar to start working").size(style::FONT_SIZE_BODY);

    column![
        hint,
        caption(palette, summary(lists)),
        caption(palette, "Right-click a list for options"),
    ]
    .spacing(style::EMPTY_STATE_GAP)
    .align_x(alignment::Horizontal::Center)
    .into()
}

/// "No lists yet" and, without `read_only`, a button that creates the first
/// list with "Import" under it.
fn empty_state<'a>(palette: Palette, read_only: bool) -> Element<'a, Message> {
    let mut content = column![caption(palette, "No lists yet")]
        .spacing(style::EMPTY_STATE_GAP)
        .align_x(alignment::Horizontal::Center);

    if !read_only {
        let create_first = button::view(
            palette,
            Variant::Primary,
            "Create your first list",
            false,
            Message::CreateListRequested,
        );
        content = content.push(create_first).push(import_button(palette));
    }

    content.into()
}

/// "Import", which is in the header or in the empty state.
fn import_button<'a>(palette: Palette) -> Element<'a, Message> {
    button::view(
        palette,
        Variant::Secondary,
        "Import",
        false,
        Message::ImportRequested,
    )
}

/// Small secondary text, for the summary and the hints.
fn caption<'a>(palette: Palette, content: impl text::IntoFragment<'a>) -> Element<'a, Message> {
    text(content)
        .size(style::FONT_SIZE_CAPTION)
        .style(move |_theme| style::text::secondary(palette))
        .into()
}

/// "<n> list(s) · <m> column(s) · <k> card(s)" for all lists.
fn summary(lists: &ListManager) -> String {
    let all_lists = lists.get_all();
    let columns: Vec<_> = all_lists
        .iter()
        .flat_map(|list| list.get_all_columns())
        .collect();
    let cards: usize = columns
        .iter()
        .map(|column| column.get_all_cards().len())
        .sum();

    [
        count(all_lists.len(), "list", "lists"),
        count(columns.len(), "column", "columns"),
        count(cards, "card", "cards"),
    ]
    .join(" · ")
}

/// The singular for 1, the plural otherwise (0 is plural).
fn count(number: usize, singular: &str, plural: &str) -> String {
    let noun = if number == 1 { singular } else { plural };

    format!("{number} {noun}")
}
