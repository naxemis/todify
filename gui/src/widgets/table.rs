// Copyright (c) 2026 naxemis
// AGPL 3.0

//! The table of a list, from `mockups/src/widgets/Table.vue`: a kanban board with
//! the columns side by side. It only displays the list and emits no messages.

// todo(screens/list): Remove this once `view` is called from the list screen.
#![expect(dead_code)]

use iced::widget::{column, container, row, scrollable, text};
use iced::{Element, Length, alignment, widget::text::Wrapping};
use todify_core::models::card::Card;
use todify_core::models::column::Column;
use todify_core::models::list::List;

use crate::app::Message;
use crate::style::{self, Palette};

/// The columns of the list, in their order. The board scrolls horizontally, the
/// cards of each column vertically.
pub(crate) fn view<'a>(palette: Palette, list: &'a List) -> Element<'a, Message> {
    let columns = list.get_all_columns();

    if columns.is_empty() {
        return container(caption(palette, "No columns yet"))
            .padding(style::WINDOW_PADDING)
            .into();
    }

    let board = row(columns
        .into_iter()
        .map(|column| board_column(palette, column)))
    .spacing(style::BOARD_COLUMN_GAP)
    .padding(style::WINDOW_PADDING)
    .align_y(alignment::Vertical::Top);

    scrollable(board)
        .direction(scrollable::Direction::Horizontal(
            scrollable::Scrollbar::default(),
        ))
        .width(Length::Fill)
        .height(Length::Fill)
        .style(move |_theme, status| style::scrollable::standard(palette, status))
        .into()
}

/// One column: its name and its cards.
fn board_column<'a>(palette: Palette, column_data: &'a Column) -> Element<'a, Message> {
    let name = text(column_data.get_name())
        .size(style::FONT_SIZE_CAPTION)
        .font(style::FONT_SEMIBOLD)
        .wrapping(Wrapping::WordOrGlyph)
        .style(move |_theme| style::text::secondary(palette));

    let cards = column_data.get_all_cards();

    let cards: Element<'a, Message> = if cards.is_empty() {
        caption(palette, "No cards")
    } else {
        column(cards.into_iter().map(|card| card_view(palette, card)))
            .spacing(style::CARD_GAP)
            .into()
    };

    // Shrink: the column grows with its cards and scrolls only when the board
    // has no more room, like `max-height: 100%` in the mockup.
    let card_list = scrollable(cards)
        .height(Length::Shrink)
        .style(move |_theme, status| style::scrollable::standard(palette, status));

    let content = column![name, card_list].spacing(style::CARD_GAP);

    container(content)
        .width(style::BOARD_COLUMN_WIDTH)
        .padding(style::BOARD_COLUMN_PADDING)
        .style(move |_theme| style::container::board_column(palette))
        .into()
}

/// One card: its name and, when there is one, its description.
fn card_view<'a>(palette: Palette, card: &'a Card) -> Element<'a, Message> {
    let name = text(card.get_name())
        .size(style::FONT_SIZE_BODY)
        .wrapping(Wrapping::WordOrGlyph);

    let mut content = column![name].spacing(style::CARD_TEXT_GAP);

    if !card.get_description().is_empty() {
        content = content.push(
            text(card.get_description())
                .size(style::FONT_SIZE_CAPTION)
                .wrapping(Wrapping::WordOrGlyph)
                .style(move |_theme| style::text::secondary(palette)),
        );
    }

    container(content)
        .width(Length::Fill)
        .padding([style::CARD_PADDING_Y, style::CARD_PADDING_X])
        .style(move |_theme| style::container::card(palette))
        .into()
}

/// Small secondary text, for the empty states.
fn caption<'a>(palette: Palette, content: &'a str) -> Element<'a, Message> {
    text(content)
        .size(style::FONT_SIZE_CAPTION)
        .style(move |_theme| style::text::secondary(palette))
        .into()
}
