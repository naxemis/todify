// Copyright (c) 2026 naxemis
// AGPL 3.0

//! The Home screen, from `mockups/src/screens/Home.vue`.

use iced::widget::{column, container, row, text};
use iced::{Element, Length, alignment};
use todify_core::managers::list_manager::ListManager;

use crate::app::Message;
use crate::locale::texts;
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

    let title = text(&texts().home.title)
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
            &texts().home.export_all,
            false,
            Message::ExportAllRequested,
        );
        header = header.push(export_all);
    }

    if has_lists && !read_only {
        let new_list = button::view(
            palette,
            Variant::Primary,
            &texts().home.new_list,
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
    let hint = text(&texts().home.hint).size(style::FONT_SIZE_BODY);

    column![
        hint,
        caption(palette, summary(lists)),
        caption(palette, &texts().home.options_hint),
    ]
    .spacing(style::EMPTY_STATE_GAP)
    .align_x(alignment::Horizontal::Center)
    .into()
}

/// "No lists yet" and, without `read_only`, a button that creates the first
/// list with "Import" under it.
fn empty_state<'a>(palette: Palette, read_only: bool) -> Element<'a, Message> {
    let mut content = column![caption(palette, &texts().home.empty)]
        .spacing(style::EMPTY_STATE_GAP)
        .align_x(alignment::Horizontal::Center);

    if !read_only {
        let create_first = button::view(
            palette,
            Variant::Primary,
            &texts().home.create_first_list,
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
        &texts().home.import,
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

    let words = &texts().home.summary;

    [
        words.lists.with_count(all_lists.len()),
        words.columns.with_count(columns.len()),
        words.cards.with_count(cards),
    ]
    .join(&words.separator)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Adds a list with one column that holds one card.
    fn add_list_with_a_card(lists: &mut ListManager, name: &str) {
        let list_id = lists.add(name).unwrap();
        let list = lists.get_mut_by_id(list_id).unwrap();
        let column_id = list.add_column("Column").unwrap();
        list.add_card(column_id, "Card").unwrap();
    }

    #[test]
    fn the_summary_counts_lists_columns_and_cards() {
        let mut lists = ListManager::new();
        assert_eq!(summary(&lists), "0 lists · 0 columns · 0 cards");

        add_list_with_a_card(&mut lists, "First");
        assert_eq!(summary(&lists), "1 list · 1 column · 1 card");

        add_list_with_a_card(&mut lists, "Second");
        assert_eq!(summary(&lists), "2 lists · 2 columns · 2 cards");
    }
}
