// Copyright (c) 2026 naxemis
// AGPL 3.0

//! The table of a list, from `mockups/src/widgets/Table.vue`: a kanban board with
//! the columns side by side. It emits [`Message::CreateColumnRequested`] from the
//! "Add column" button, [`Message::CreateCardRequested`] from the "Add card"
//! button of a column, [`Message::ColumnMenuOpened`] on a right click on a column
//! name and [`Message::CardMenuOpened`] on a right click on a card.

use iced::widget::{column, container, mouse_area, row, scrollable, stack, text, text::Wrapping};
use iced::{Element, Length, Padding, alignment};
use std::iter;
use todify_core::models::card::Card;
use todify_core::models::column::Column;
use todify_core::models::list::List;

use crate::app::Message;
use crate::style::{self, Palette};
use crate::widgets::button::{self, Variant};

/// The columns of the list, in their order, then the "Add column" box. The board
/// scrolls horizontally, the cards of each column vertically.
pub(crate) fn view<'a>(palette: Palette, list: &'a List) -> Element<'a, Message> {
    let list_id = list.get_id();

    // todo(widgets/table): feat/gui-board-drag adds the drop slot here and dims
    // the dragged item.
    let columns = list
        .get_all_columns()
        .into_iter()
        .map(|column| board_column(palette, list_id, column))
        .chain(iter::once(add_column_box(palette, list_id)));

    let board = row(columns)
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

/// One column: its name, its cards and the "Add card" button. A right click on
/// the name opens the menu of the column.
fn board_column<'a>(
    palette: Palette,
    list_id: u16,
    column_data: &'a Column,
) -> Element<'a, Message> {
    let column_id = column_data.get_id();

    let name = text(column_data.get_name())
        .size(style::FONT_SIZE_CAPTION)
        .font(style::FONT_SEMIBOLD)
        .wrapping(Wrapping::WordOrGlyph)
        .style(move |_theme| style::text::secondary(palette));

    // The container takes the full width, so the menu also opens beside a short
    // name.
    // todo(widgets/table): feat/gui-board-drag starts a column drag on a left press
    // here.
    let name = mouse_area(container(name).width(Length::Fill))
        .on_right_press(Message::ColumnMenuOpened(list_id, column_id));

    let mut content = column![name].spacing(style::CARD_GAP);

    let cards = column_data.get_all_cards();

    if !cards.is_empty() {
        let cards = column(
            cards
                .into_iter()
                .map(|card| card_view(palette, list_id, column_id, card)),
        )
        .spacing(style::CARD_GAP);

        // Shrink: the column grows with its cards and scrolls only when the
        // board has no more room, like `max-height: 100%` in the mockup.
        content = content.push(
            scrollable(cards)
                .height(Length::Shrink)
                .style(move |_theme, status| style::scrollable::standard(palette, status)),
        );
    }

    let add_card = button::view(
        palette,
        Variant::Secondary,
        "Add card",
        true,
        Message::CreateCardRequested(list_id, column_id),
    );

    // A `column` lays out its children in order, so many cards would take all the
    // height and leave none for a button after them. The bottom padding keeps
    // that room free, and the upper layer of the stack puts the button in it.
    let above_button =
        container(content).padding(Padding::ZERO.bottom(style::CARD_GAP + button::HEIGHT));
    let add_card = container(add_card).align_bottom(Length::Fill);

    column_box(palette, stack![above_button, add_card].into())
}

/// The box after the last column, shaped like a column, with the "Add column"
/// button.
fn add_column_box<'a>(palette: Palette, list_id: u16) -> Element<'a, Message> {
    let add_column = button::view(
        palette,
        Variant::Secondary,
        "Add column",
        true,
        Message::CreateColumnRequested(list_id),
    );

    column_box(palette, add_column)
}

/// The width, padding and look that every box on the board shares.
fn column_box<'a>(palette: Palette, content: Element<'a, Message>) -> Element<'a, Message> {
    container(content)
        .width(style::BOARD_COLUMN_WIDTH)
        .padding(style::BOARD_COLUMN_PADDING)
        .style(move |_theme| style::container::board_column(palette))
        .into()
}

/// One card: its name and, when there is one, its description. A right click
/// anywhere on it opens the menu of the card.
fn card_view<'a>(
    palette: Palette,
    list_id: u16,
    column_id: u8,
    card: &'a Card,
) -> Element<'a, Message> {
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

    let tile = container(content)
        .width(Length::Fill)
        .padding([style::CARD_PADDING_Y, style::CARD_PADDING_X])
        .style(move |_theme| style::container::card(palette));

    // todo(widgets/table): feat/gui-board-drag starts a card drag on a left press.
    mouse_area(tile)
        .on_right_press(Message::CardMenuOpened(list_id, column_id, card.get_id()))
        .into()
}
