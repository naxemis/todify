// Copyright (c) 2026 naxemis
// AGPL 3.0

//! The Home screen, from `mockups/src/screens/Home.vue`.

use iced::widget::{column, container, row, text, text_input};
use iced::{Element, Length, alignment, widget};
use todify_core::managers::list_manager::ListManager;

use crate::app::{ListForm, ListFormMode, Message};
use crate::screens::sidebar_layout;
use crate::style::{self, Palette};
use crate::widgets::button::{self, Variant};

/// The name field of the list form, for the focus task.
pub(crate) const LIST_NAME_ID: widget::Id = widget::Id::new("list-name");

/// The header and, under it, the form, the hint or the empty state.
pub(crate) fn view<'a>(
    palette: Palette,
    lists: &'a ListManager,
    form: Option<&'a ListForm>,
) -> Element<'a, Message> {
    let has_lists = !lists.get_all().is_empty();

    let title = text("Lists")
        .size(style::FONT_SIZE_SCREEN_TITLE)
        .font(style::FONT_SEMIBOLD)
        .width(Length::Fill);

    let mut header = row![title]
        .spacing(style::SCREEN_HEADER_ITEM_GAP)
        .align_y(alignment::Vertical::Center);

    if form.is_none() && has_lists {
        header = header.push(button::view(
            palette,
            Variant::Primary,
            "New list",
            false,
            Message::CreateListRequested,
        ));
    }

    let block = match form {
        Some(form) => list_form(palette, form),
        None if has_lists => hint(palette, lists),
        None => empty_state(palette),
    };

    let content = column![header, container(block).center(Length::Fill)]
        .spacing(style::SCREEN_HEADER_GAP)
        .padding(style::WINDOW_PADDING);

    // Home is not a list, so nothing is selected.
    sidebar_layout(palette, lists, None, content)
}

/// The form that names a new list or renames one.
fn list_form<'a>(palette: Palette, form: &'a ListForm) -> Element<'a, Message> {
    let (title, submit_label) = match form.mode {
        ListFormMode::Create => ("New list", "Create"),
        ListFormMode::Rename(_) => ("Rename list", "Rename"),
    };

    let title = text(title)
        .size(style::FONT_SIZE_BODY)
        .font(style::FONT_SEMIBOLD);

    // `text_input` has no height, so the padding makes up the row height.
    let line = style::FONT_SIZE_BODY * style::LINE_HEIGHT;
    let padding_y = (style::ROW_HEIGHT - line) / 2.0;

    let field = text_input("List name", &form.name)
        .id(LIST_NAME_ID)
        .size(style::FONT_SIZE_BODY)
        .line_height(text::LineHeight::Relative(style::LINE_HEIGHT))
        .padding([padding_y, style::ROW_PADDING_X + style::BORDER_WIDTH])
        .style(move |_theme, status| style::text_field::standard(palette, status))
        .on_input(Message::ListNameChanged)
        .on_submit(Message::ListFormSubmitted);

    let buttons = row![
        button::view(
            palette,
            Variant::Secondary,
            "Cancel",
            false,
            Message::ListFormCancelled
        ),
        button::view(
            palette,
            Variant::Primary,
            submit_label,
            false,
            Message::ListFormSubmitted
        ),
    ]
    .spacing(style::BUTTON_GAP);

    column![title, field, container(buttons).align_right(Length::Fill)]
        .spacing(style::EMPTY_STATE_GAP)
        .width(style::LIST_FORM_WIDTH)
        .into()
}

/// Tells the user to pick a list, with a summary of all lists.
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

fn empty_state<'a>(palette: Palette) -> Element<'a, Message> {
    column![
        caption(palette, "No lists yet"),
        button::view(
            palette,
            Variant::Primary,
            "Create your first list",
            false,
            Message::CreateListRequested
        ),
    ]
    .spacing(style::EMPTY_STATE_GAP)
    .align_x(alignment::Horizontal::Center)
    .into()
}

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
