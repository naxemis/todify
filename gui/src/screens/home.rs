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
/// the header has "Export all" and "New list". Naming a list happens in the list
/// name dialog, not here. With `read_only` the header shows the "Read-only"
/// label instead of those buttons, and nothing offers an edit.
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

    if read_only {
        header = header.push(read_only_label(palette));
    } else if has_lists {
        let export_all = button::view(
            palette,
            Variant::Secondary,
            "Export all",
            false,
            Message::ExportAllRequested,
        );
        let new_list = button::view(
            palette,
            Variant::Primary,
            "New list",
            false,
            Message::CreateListRequested,
        );
        header = header.push(export_all).push(new_list);
    }

    let block = if has_lists {
        hint(palette, lists, read_only)
    } else {
        empty_state(palette, read_only)
    };

    let content = column![header, container(block).center(Length::Fill)]
        .spacing(style::SCREEN_HEADER_GAP)
        .padding(style::WINDOW_PADDING);

    // Home is not a list, so nothing is selected.
    sidebar_layout(palette, lists, None, content)
}

/// Tells the user to pick a list, with a summary of all lists. Without
/// `read_only` it also says that a right click on a list opens its options.
fn hint<'a>(palette: Palette, lists: &ListManager, read_only: bool) -> Element<'a, Message> {
    let hint = text("Select a list in the sidebar to start working").size(style::FONT_SIZE_BODY);

    let mut content = column![hint, caption(palette, summary(lists))]
        .spacing(style::EMPTY_STATE_GAP)
        .align_x(alignment::Horizontal::Center);

    if !read_only {
        content = content.push(caption(palette, "Right-click a list for options"));
    }

    content.into()
}

/// "No lists yet" and, without `read_only`, a button that creates the first
/// list.
fn empty_state<'a>(palette: Palette, read_only: bool) -> Element<'a, Message> {
    let mut content = column![caption(palette, "No lists yet")]
        .spacing(style::EMPTY_STATE_GAP)
        .align_x(alignment::Horizontal::Center);

    if !read_only {
        content = content.push(button::view(
            palette,
            Variant::Primary,
            "Create your first list",
            false,
            Message::CreateListRequested,
        ));
    }

    content.into()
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
