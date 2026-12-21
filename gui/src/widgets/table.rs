// Copyright (c) 2026 naxemis
// AGPL 3.0

//! The table of a list, from `mockups/src/widgets/Table.vue`: a kanban board with
//! the columns side by side. It emits [`Message::CreateColumnRequested`] from the
//! "Add column" button, [`Message::CreateCardRequested`] from the "Add card"
//! button of a column, [`Message::ColumnMenuOpened`] on a right click on a column
//! name and [`Message::CardMenuOpened`] on a right click on a card. A left press
//! on a column name emits [`Message::ColumnDragStarted`], on a card
//! [`Message::CardDragStarted`]. During a drag it also emits
//! [`Message::DropPlaceHovered`] and [`Message::DropPlaceLeft`].

use iced::widget::{
    MouseArea, column, container, mouse_area, row, scrollable, stack, text, text::Wrapping,
};
use iced::{Element, Length, Padding, alignment};
use std::iter;
use todify_core::models::card::Card;
use todify_core::models::column::Column;
use todify_core::models::list::List;

use crate::app::{Drag, Message};
use crate::style::{self, Palette};
use crate::widgets::button::{self, Variant};

/// The columns of the list, in their order, then the "Add column" box. The board
/// scrolls horizontally, the cards of each column vertically. The drop zones
/// report the cursor only while `drag` is something.
pub(crate) fn view<'a>(
    palette: Palette,
    list: &'a List,
    drag: Option<&Drag>,
) -> Element<'a, Message> {
    let list_id = list.get_id();
    let dragging = drag.is_some();

    // todo(widgets/table): feat/gui-board-drag adds the drop slot here and dims
    // the dragged item.
    let all_columns = list.get_all_columns();

    // The number of columns stands for "Add column". A full list has one column
    // more than `u8` can count, and then the box reports nothing.
    let on_add_column = u8::try_from(all_columns.len())
        .ok()
        .filter(|_| dragging)
        .map(|count| Message::DropPlaceHovered(count, None));
    let add_column = drop_zone(mouse_area(add_column_box(palette, list_id)), on_add_column);

    let columns = all_columns
        .into_iter()
        .map(|column| board_column(palette, list_id, column, dragging))
        .chain(iter::once(add_column.into()));

    let board = row(columns)
        .spacing(style::BOARD_COLUMN_GAP)
        .padding(style::WINDOW_PADDING)
        .align_y(alignment::Vertical::Top);

    let board = scrollable(board)
        .direction(scrollable::Direction::Horizontal(
            scrollable::Scrollbar::default(),
        ))
        .width(Length::Fill)
        .height(Length::Fill)
        .style(move |_theme, status| style::scrollable::standard(palette, status));

    // The area is there without a drag too: a different root widget would reset
    // the scroll of the board when the drag starts.
    let mut board = mouse_area(board);

    if dragging {
        board = board.on_exit(Message::DropPlaceLeft);
    }

    board.into()
}

/// Makes `area` emit `on_enter`, if there is one, when the cursor enters it. The
/// zones must not overlap or nest: an outer area does not get a new enter when
/// the cursor goes back to it from an inner one.
fn drop_zone<'a>(
    area: MouseArea<'a, Message>,
    on_enter: Option<Message>,
) -> MouseArea<'a, Message> {
    match on_enter {
        Some(message) => area.on_enter(message),
        None => area,
    }
}

/// One column: its name, its cards and the "Add card" button. A right click on
/// the name opens the menu of the column, a left press starts its drag.
fn board_column<'a>(
    palette: Palette,
    list_id: u16,
    column_data: &'a Column,
    dragging: bool,
) -> Element<'a, Message> {
    let column_id = column_data.get_id();
    // Places run from zero without gaps, so a place is also an index.
    let column_index = column_data.get_place();

    // The message of a zone where the slot stands before the card at
    // `card_index`; none without a drag.
    let on_hover = |card_index: u16| {
        dragging.then_some(Message::DropPlaceHovered(
            column_index,
            Some((column_id, card_index)),
        ))
    };

    let name = text(column_data.get_name())
        .size(style::FONT_SIZE_CAPTION)
        .font(style::FONT_SEMIBOLD)
        .wrapping(Wrapping::WordOrGlyph)
        .style(move |_theme| style::text::secondary(palette));

    // The container takes the full width, so the menu and the drag also start
    // beside a short name.
    let name = mouse_area(container(name).width(Length::Fill))
        .on_press(Message::ColumnDragStarted(list_id, column_id))
        .on_right_press(Message::ColumnMenuOpened(list_id, column_id));
    let name = drop_zone(name, on_hover(0));

    let mut content = column![name].spacing(style::CARD_GAP);

    let cards = column_data.get_all_cards();
    let card_count = u16::try_from(cards.len()).ok();

    if !cards.is_empty() {
        let cards = column(cards.into_iter().map(|card| {
            let on_enter = on_hover(card.get_place());
            card_view(palette, list_id, column_id, card, on_enter)
        }))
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

    // The zone under the cards covers exactly the room kept free above, so it
    // does not overlap the other zones. It cannot wrap the outer container,
    // which is as tall as the whole column.
    let below_cards = mouse_area(container(add_card).padding(Padding::ZERO.top(style::CARD_GAP)));
    let below_cards = drop_zone(below_cards, card_count.and_then(on_hover));
    let add_card = container(below_cards).align_bottom(Length::Fill);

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
/// anywhere on it opens the menu of the card, a left press starts its drag.
/// Emits `on_enter`, if there is one, when the cursor enters it.
fn card_view<'a>(
    palette: Palette,
    list_id: u16,
    column_id: u8,
    card: &'a Card,
    on_enter: Option<Message>,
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

    let tile = mouse_area(tile)
        .on_press(Message::CardDragStarted(list_id, column_id, card.get_id()))
        .on_right_press(Message::CardMenuOpened(list_id, column_id, card.get_id()));

    drop_zone(tile, on_enter).into()
}
