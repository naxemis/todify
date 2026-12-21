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
//!
//! The dragged column or card stays in its place, dimmed by colors only, and a
//! slot shows where it will land. Iced keeps the state of a widget, such as the
//! scroll of the cards, by its position among its siblings. So every column and
//! card is wrapped together with the place for a slot before it, which holds an
//! empty space when there is none, and no position changes when the slot moves.

use iced::widget::{
    MouseArea, column, container, mouse_area, row, scrollable, space, stack, text, text::Wrapping,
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
/// report the cursor only while `drag` is something. The dimming and the slot
/// appear only when what `drag` names is in `list`.
pub(crate) fn view<'a>(
    palette: Palette,
    list: &'a List,
    drag: Option<&Drag>,
) -> Element<'a, Message> {
    let list_id = list.get_id();
    let dragging = drag.is_some();

    let shown = drag.and_then(|drag| drag_in_list(list, drag));
    let slot_index = match shown {
        Some(&Drag::Column { drop_index, .. }) => drop_index,
        _ => None,
    };
    // The slot before the box at `index`, with the gap between the two.
    let slot_before = |index: Option<u8>| {
        let slot = index
            .filter(|&index| slot_index == Some(index))
            .map(|index| column_slot(palette, index));

        slot_or_space(slot, Padding::ZERO.right(style::BOARD_COLUMN_GAP))
    };

    let all_columns = list.get_all_columns();

    // The number of columns stands for "Add column". A full list has one column
    // more than `u8` can count, and then the box reports nothing.
    let column_count = u8::try_from(all_columns.len()).ok();
    let on_add_column = column_count
        .filter(|_| dragging)
        .map(|count| Message::DropPlaceHovered(count, None));
    let add_column = drop_zone(mouse_area(add_column_box(palette, list_id)), on_add_column);

    let add_column = row![slot_before(column_count), add_column];

    let columns = all_columns
        .into_iter()
        .map(|column| {
            let content = board_column(palette, list_id, column, dragging, shown);
            row![slot_before(Some(column.get_place())), content].into()
        })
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

/// `drag` when what it names is in `list`: the dragged column, or the dragged
/// card and, if there is a drop place, the target column.
fn drag_in_list<'a>(list: &List, drag: &'a Drag) -> Option<&'a Drag> {
    let columns = list.get_all_columns();
    let find = |id: u8| columns.iter().find(|column| column.get_id() == id);

    let found = match *drag {
        Drag::Column {
            list_id, column_id, ..
        } => list_id == list.get_id() && find(column_id).is_some(),
        Drag::Card {
            list_id,
            column_id,
            card_id,
            target,
        } => {
            list_id == list.get_id()
                && find(column_id).is_some_and(|column| {
                    column
                        .get_all_cards()
                        .iter()
                        .any(|card| card.get_id() == card_id)
                })
                && target.is_none_or(|(target_id, _)| find(target_id).is_some())
        }
    };

    found.then_some(drag)
}

/// The first child of a wrapper: `slot` with `gap` around it, or an empty space
/// that takes no room. The gap is outside the zone of the slot.
fn slot_or_space<'a>(slot: Option<Element<'a, Message>>, gap: Padding) -> Element<'a, Message> {
    match slot {
        Some(slot) => container(slot).padding(gap).into(),
        None => space().into(),
    }
}

/// The empty box where the dragged column will land. It reports its own place,
/// so it does not move away from under the cursor.
fn column_slot<'a>(palette: Palette, drop_index: u8) -> Element<'a, Message> {
    let slot = container(space())
        .width(style::BOARD_COLUMN_WIDTH)
        .height(Length::Fill)
        .style(move |_theme| style::container::drop_slot_column(palette));

    mouse_area(slot)
        .on_enter(Message::DropPlaceHovered(drop_index, None))
        .into()
}

/// The empty box where the dragged card will land. Emits `on_enter` when the
/// cursor enters it.
fn card_slot<'a>(palette: Palette, on_enter: Message) -> Element<'a, Message> {
    // todo(widgets/table): feat/gui-board-drag removes the card slot. The
    // mockups dropped its height token, so until then it is only its outline.
    let slot = container(space())
        .width(Length::Fill)
        .style(move |_theme| style::container::drop_slot_card(palette));

    mouse_area(slot).on_enter(on_enter).into()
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
/// the name opens the menu of the column, a left press starts its drag. `drag`
/// is the drag of something in this list, and decides what is dimmed here and
/// where the card slot stands.
fn board_column<'a>(
    palette: Palette,
    list_id: u16,
    column_data: &'a Column,
    dragging: bool,
    drag: Option<&Drag>,
) -> Element<'a, Message> {
    let column_id = column_data.get_id();
    // Places run from zero without gaps, so a place is also an index.
    let column_index = column_data.get_place();

    let dimmed = matches!(
        drag,
        Some(&Drag::Column { column_id: id, .. }) if id == column_id
    );
    // Card IDs repeat between columns, so the column is compared too.
    let dragged_card = match drag {
        Some(&Drag::Card {
            column_id: id,
            card_id,
            ..
        }) if id == column_id => Some(card_id),
        _ => None,
    };
    let slot_index = match drag {
        Some(&Drag::Card {
            target: Some((id, index)),
            ..
        }) if id == column_id => Some(index),
        _ => None,
    };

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
        .style(move |_theme| {
            if dimmed {
                style::text::drag_source(palette)
            } else {
                style::text::secondary(palette)
            }
        });

    // The container takes the full width, so the menu and the drag also start
    // beside a short name.
    let name = mouse_area(container(name).width(Length::Fill))
        .on_press(Message::ColumnDragStarted(list_id, column_id))
        .on_right_press(Message::ColumnMenuOpened(list_id, column_id));
    let name = drop_zone(name, on_hover(0));

    let mut content = column![name].spacing(style::CARD_GAP);

    let cards = column_data.get_all_cards();
    let card_count = u16::try_from(cards.len()).ok();

    // The slot that stands before the card at `index`, if it does.
    let slot_at = |index: u16| {
        slot_index
            .filter(|&slot| slot == index)
            .and_then(on_hover)
            .map(|on_enter| card_slot(palette, on_enter))
    };

    let mut items: Vec<Element<'a, Message>> = cards
        .into_iter()
        .map(|card| {
            let slot = slot_or_space(
                slot_at(card.get_place()),
                Padding::ZERO.bottom(style::CARD_GAP),
            );
            let card_dimmed = dimmed || dragged_card == Some(card.get_id());
            let on_enter = on_hover(card.get_place());
            let card = card_view(palette, list_id, column_id, card, card_dimmed, on_enter);

            column![slot, card].into()
        })
        .collect();

    // After the last card the slot is one more child, so it moves no other.
    items.extend(card_count.and_then(slot_at));

    if !items.is_empty() {
        let cards = column(items).spacing(style::CARD_GAP);

        // Shrink: the column grows with its cards and scrolls only when the
        // board has no more room, like `max-height: 100%` in the mockup.
        content = content.push(
            scrollable(cards)
                .height(Length::Shrink)
                .style(move |_theme, status| style::scrollable::standard(palette, status)),
        );
    }

    let variant = if dimmed {
        Variant::SecondaryDragSource
    } else {
        Variant::Secondary
    };
    let add_card = button::view(
        palette,
        variant,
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

    column_box(palette, stack![above_button, add_card].into(), dimmed)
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

    column_box(palette, add_column, false)
}

/// The width, padding and look that every box on the board shares. `dimmed` is
/// the look of the dragged column.
fn column_box<'a>(
    palette: Palette,
    content: Element<'a, Message>,
    dimmed: bool,
) -> Element<'a, Message> {
    container(content)
        .width(style::BOARD_COLUMN_WIDTH)
        .padding(style::BOARD_COLUMN_PADDING)
        .style(move |_theme| {
            if dimmed {
                style::container::board_column_drag_source(palette)
            } else {
                style::container::board_column(palette)
            }
        })
        .into()
}

/// One card: its name and, when there is one, its description. A right click
/// anywhere on it opens the menu of the card, a left press starts its drag.
/// Emits `on_enter`, if there is one, when the cursor enters it. `dimmed` is
/// the look of a dragged card.
fn card_view<'a>(
    palette: Palette,
    list_id: u16,
    column_id: u8,
    card: &'a Card,
    dimmed: bool,
    on_enter: Option<Message>,
) -> Element<'a, Message> {
    let mut name = text(card.get_name())
        .size(style::FONT_SIZE_BODY)
        .wrapping(Wrapping::WordOrGlyph);

    // Without a style the name inherits the text color of the window.
    if dimmed {
        name = name.style(move |_theme| style::text::drag_source(palette));
    }

    let mut content = column![name].spacing(style::CARD_TEXT_GAP);

    if !card.get_description().is_empty() {
        content = content.push(
            text(card.get_description())
                .size(style::FONT_SIZE_CAPTION)
                .wrapping(Wrapping::WordOrGlyph)
                .style(move |_theme| {
                    if dimmed {
                        style::text::drag_source(palette)
                    } else {
                        style::text::secondary(palette)
                    }
                }),
        );
    }

    let tile = container(content)
        .width(Length::Fill)
        .padding([style::CARD_PADDING_Y, style::CARD_PADDING_X])
        .style(move |_theme| {
            if dimmed {
                style::container::card_drag_source(palette)
            } else {
                style::container::card(palette)
            }
        });

    let tile = mouse_area(tile)
        .on_press(Message::CardDragStarted(list_id, column_id, card.get_id()))
        .on_right_press(Message::CardMenuOpened(list_id, column_id, card.get_id()));

    drop_zone(tile, on_enter).into()
}
