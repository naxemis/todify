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
//! In read-only mode the board has neither add button, nor the box of
//! "Add column". The widget still emits the menu and drag messages; the app
//! stops them.
//!
//! The cards of a column stand in the order of the sort of the list, also in
//! read-only mode. Without a sort they stand in the order of their places.
//!
//! During a drag the board shows the order it will have after the release: the
//! dragged column or card itself stands at its destination, dimmed by colors
//! only. In a sorted list the cursor chooses only the column of a card: the app
//! names the place it takes in the manual order, and the sort, which goes over
//! the preview too, decides where the card stands.
//!
//! Iced keeps the state of a widget, such as the scroll of the cards, by its
//! position among its siblings, and it has no keyed row. So the columns are not
//! in a `row`: they are layers of a `stack` in the order of their IDs, which a
//! move does not change, and a `pin` draws each one at its place on the board.

use iced::widget::{
    MouseArea, column, container, keyed_column, mouse_area, pin, rich_text, scrollable, span,
    stack, text, text::Span, text::Wrapping,
};
use iced::{Element, Length, Padding};
use std::ptr;
use todify_core::models::card::Card;
use todify_core::models::column::Column;
use todify_core::models::list::List;
use todify_core::models::property::Property;

use crate::app::{Drag, Message};
use crate::locale::texts;
use crate::style::{self, Palette};
use crate::widgets::button::{self, Variant};
use crate::widgets::property::value_text;

/// What a drag changes on the board. The default changes nothing.
#[derive(Clone, Copy, Default)]
struct Preview<'a> {
    /// The ID of the dragged column.
    dragged_column: Option<u8>,
    dragged_card: Option<DraggedCard<'a>>,
}

#[derive(Clone, Copy)]
struct DraggedCard<'a> {
    card: &'a Card,
    /// The column that holds the card in the list.
    source_id: u8,
    /// The ID of the target column first and the place of the card in it,
    /// before the sort, second. `None` leaves the card at its original place.
    destination: Option<(u8, u16)>,
}

/// The columns of the list, in the order of the preview, then, without
/// `read_only`, the "Add column" box. The board scrolls horizontally, the cards
/// of each column vertically. The drop zones report the cursor only while `drag`
/// is something. `drag` changes the order and the colors only when what it names
/// is in `list`.
pub(crate) fn view<'a>(
    palette: Palette,
    list: &'a List,
    drag: Option<&Drag>,
    read_only: bool,
) -> Element<'a, Message> {
    let list_id = list.get_id();
    let properties = list.get_all_properties();
    let dragging = drag.is_some();
    let preview = drag
        .and_then(|drag| drag_in_list(list, drag))
        .map(|drag| preview_of(list, drag))
        .unwrap_or_default();

    let mut all_columns = list.get_all_columns();

    if let Some(&Drag::Column {
        column_id,
        drop_index: Some(drop_index),
        ..
    }) = drag
        && preview.dragged_column == Some(column_id)
    {
        move_column(&mut all_columns, column_id, usize::from(drop_index));
    }

    // "Add column" stands for the last place. A list without columns has none,
    // and nothing in it can be dragged.
    let on_add_column = all_columns
        .len()
        .checked_sub(1)
        .and_then(|last| u8::try_from(last).ok())
        .filter(|_| dragging)
        .map(|last| Message::DropPlaceHovered(last, None));

    // The place of "Add column" on the board is after all the columns. Read-only
    // mode has no such box.
    let add_column_place = all_columns.len();
    let add_column: Option<Element<'a, Message>> = (!read_only).then(|| {
        let add_column = drop_zone(mouse_area(add_column_box(palette, list_id)), on_add_column);

        pin(add_column).x(box_x(add_column_place)).into()
    });
    let board_width = boxes_width(add_column_place + usize::from(add_column.is_some()));

    // The layers go by column ID, not by place, so that every column keeps the
    // state of its widgets when it moves.
    let mut placed_columns: Vec<(usize, &Column)> = all_columns.into_iter().enumerate().collect();
    placed_columns.sort_by_key(|(_, column)| column.get_id());

    let columns = placed_columns.into_iter().map(|(index, column)| {
        let place = u8::try_from(index).ok().filter(|_| dragging);
        let content = board_column(
            palette,
            list,
            column,
            &properties,
            place,
            preview,
            read_only,
        );

        pin(content).x(box_x(index)).into()
    });

    let board = stack(columns.chain(add_column))
        .width(board_width)
        .height(Length::Fill);
    let board = container(board).padding(style::WINDOW_PADDING);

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

/// The distance from the first box on the board to the box at `place`. All boxes
/// have the same width.
fn box_x(place: usize) -> f32 {
    place as f32 * (style::BOARD_COLUMN_WIDTH + style::BOARD_COLUMN_GAP)
}

/// The width of `count` boxes side by side, with a gap only between two of them.
fn boxes_width(count: usize) -> f32 {
    count
        .checked_sub(1)
        .map_or(0.0, |last| box_x(last) + style::BOARD_COLUMN_WIDTH)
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

/// What `drag`, which must name things that are in `list`, changes on the
/// board.
fn preview_of<'a>(list: &'a List, drag: &Drag) -> Preview<'a> {
    match *drag {
        Drag::Column { column_id, .. } => Preview {
            dragged_column: Some(column_id),
            dragged_card: None,
        },
        Drag::Card {
            column_id,
            card_id,
            target,
            ..
        } => Preview {
            dragged_column: None,
            dragged_card: list
                .get_card_by_id(column_id, card_id)
                .map(|card| DraggedCard {
                    card,
                    source_id: column_id,
                    destination: target.filter(|&(target_id, place)| {
                        // The places are counted without the dragged card.
                        list.get_column_by_id(target_id).is_some_and(|target| {
                            let others =
                                target.get_all_cards().len() - usize::from(target_id == column_id);
                            usize::from(place) <= others
                        })
                    }),
                }),
        },
    }
}

/// Moves the column with `column_id` to `index`. An index out of range changes
/// nothing.
fn move_column(columns: &mut Vec<&Column>, column_id: u8, index: usize) {
    if index < columns.len()
        && let Some(from) = columns
            .iter()
            .position(|column| column.get_id() == column_id)
    {
        let dragged = columns.remove(from);
        columns.insert(index, dragged);
    }
}

/// The cards that the column of `list` draws, in the order of the preview: by
/// place, with the dragged card at its destination, and then by the sort of the
/// list.
fn preview_cards<'a>(
    list: &List,
    column: &'a Column,
    dragged: Option<DraggedCard<'a>>,
) -> Vec<&'a Card> {
    let mut cards = column.get_all_cards();

    if let Some(DraggedCard {
        card: dragged,
        source_id,
        destination: Some((target_id, place)),
    }) = dragged
    {
        // By reference, because card IDs repeat between columns.
        if column.get_id() == source_id {
            cards.retain(|&card| !ptr::eq(card, dragged));
        }
        if column.get_id() == target_id {
            cards.insert(usize::from(place), dragged);
        }
    }

    // Last, over the order that the places will have after the drop. The sort
    // is stable, so the preview and the board after the drop cannot differ.
    list.sort_cards(&mut cards);

    cards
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

/// One column: its name, its cards and, without `read_only`, the "Add card"
/// button. A right click on the name opens the menu of the column, a left press
/// starts its drag. `place` is the place of the column on the board, given only
/// during a drag; without it the drop zones report nothing.
fn board_column<'a>(
    palette: Palette,
    list: &List,
    column_data: &'a Column,
    properties: &[&'a Property],
    place: Option<u8>,
    preview: Preview<'a>,
    read_only: bool,
) -> Element<'a, Message> {
    let list_id = list.get_id();
    let column_id = column_data.get_id();
    let dimmed = preview.dragged_column == Some(column_id);

    // The message of a zone that stands for the card place `card_place`.
    let on_hover = |card_place: u16| {
        place.map(|place| Message::DropPlaceHovered(place, Some((column_id, card_place))))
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

    let cards = preview_cards(list, column_data, preview.dragged_card);
    let is_dragged = |card: &Card| {
        preview
            .dragged_card
            .is_some_and(|dragged| ptr::eq(card, dragged.card))
    };

    // Below the cards is the place after all of them, not counting the dragged
    // one.
    let other_cards = cards.iter().filter(|&&card| !is_dragged(card)).count();
    let below_place = u16::try_from(other_cards).ok();

    if !cards.is_empty() {
        let items = cards.into_iter().enumerate().map(|(index, card)| {
            // A dragged card drawn here may come from another column. Its
            // messages still name that one.
            let home_id = match preview.dragged_card {
                Some(dragged) if ptr::eq(card, dragged.card) => dragged.source_id,
                _ => column_id,
            };
            let card_dimmed = dimmed || is_dragged(card);
            let on_enter = u16::try_from(index).ok().and_then(on_hover);
            let view = card_view(
                palette,
                list_id,
                home_id,
                card,
                properties,
                card_dimmed,
                on_enter,
            );

            ((home_id, card.get_id()), view)
        });
        let cards = keyed_column(items).spacing(style::CARD_GAP);

        // Shrink: the column grows with its cards and scrolls only when the
        // board has no more room, like `max-height: 100%` in the mockup.
        content = content.push(
            scrollable(cards)
                .height(Length::Shrink)
                .style(move |_theme, status| style::scrollable::standard(palette, status)),
        );
    }

    // Without a button there is no room to keep free below the cards.
    if read_only {
        return column_box(palette, content.into(), dimmed);
    }

    let variant = if dimmed {
        Variant::SecondaryDragSource
    } else {
        Variant::Secondary
    };
    let add_card = button::view(
        palette,
        variant,
        &texts().table.add_card,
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
    let below_cards = drop_zone(below_cards, below_place.and_then(on_hover));
    let add_card = container(below_cards).align_bottom(Length::Fill);

    column_box(palette, stack![above_button, add_card].into(), dimmed)
}

/// The box after the last column, shaped like a column, with the "Add column"
/// button.
fn add_column_box<'a>(palette: Palette, list_id: u16) -> Element<'a, Message> {
    let add_column = button::view(
        palette,
        Variant::Secondary,
        &texts().table.add_column,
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

/// One card: its name, its description when there is one, and a line for each
/// of the `properties` of the list that it has filled in, in their order. A
/// right click anywhere on it opens the menu of the card, a left press starts
/// its drag. Emits `on_enter`, if there is one, when the cursor enters it.
/// `dimmed` is the look of a dragged card.
fn card_view<'a>(
    palette: Palette,
    list_id: u16,
    column_id: u8,
    card: &'a Card,
    properties: &[&'a Property],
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
                .style(move |_theme| detail_style(palette, dimmed)),
        );
    }

    let lines = properties.iter().filter_map(|property| {
        let value = value_text(property, card.get_value(property.get_id()))?;

        Some(property_line(palette, property.get_name(), value, dimmed))
    });
    content = content.extend(lines);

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

/// `Name: value`, with `Name:` semibold. It is one text with two weights, so it
/// wraps as one. Without links it takes no mouse events, so the card under it
/// gets them all.
fn property_line<'a>(
    palette: Palette,
    name: &str,
    value: String,
    dimmed: bool,
) -> Element<'a, Message> {
    // The type of a link has to be named, also when no span has one.
    let spans: [Span<'a, ()>; 2] = [
        span(format!("{name}:")).font(style::FONT_SEMIBOLD),
        span(format!(" {value}")),
    ];

    rich_text(spans)
        .size(style::FONT_SIZE_CAPTION)
        .wrapping(Wrapping::WordOrGlyph)
        .style(move |_theme| detail_style(palette, dimmed))
        .into()
}

/// The text color of what a card shows under its name.
fn detail_style(palette: Palette, dimmed: bool) -> text::Style {
    if dimmed {
        style::text::drag_source(palette)
    } else {
        style::text::secondary(palette)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use todify_core::managers::list_manager::ListManager;
    use todify_core::models::card_sort::{CardSort, SortDirection};
    use todify_core::models::property::PropertyKind;
    use todify_core::models::property_value::PropertyValue;

    /// A list with a number property and two columns. The first holds the card
    /// `Dragged`. The second holds `Three`, `Empty` and `One`, in this order of
    /// places, with the values that their names say.
    struct Board {
        lists: ListManager,
        list_id: u16,
        property_id: u16,
        source_id: u8,
        target_id: u8,
        dragged_id: u16,
    }

    impl Board {
        fn new(dragged_value: i64) -> Self {
            let mut lists = ListManager::new();
            let list_id = lists.add("List").unwrap();
            let list = lists.get_mut_by_id(list_id).unwrap();
            let property_id = list
                .add_property("Estimate", PropertyKind::Number, &[])
                .unwrap();
            let source_id = list.add_column("Source").unwrap();
            let target_id = list.add_column("Target").unwrap();
            let mut add = |column_id, name, value: Option<i64>| {
                let card_id = list.add_card(column_id, name).unwrap();
                let value = value.map(PropertyValue::Number);
                list.set_card_value(column_id, card_id, property_id, value)
                    .unwrap();

                card_id
            };
            let dragged_id = add(source_id, "Dragged", Some(dragged_value));
            add(target_id, "Three", Some(3));
            add(target_id, "Empty", None);
            add(target_id, "One", Some(1));

            Self {
                lists,
                list_id,
                property_id,
                source_id,
                target_id,
                dragged_id,
            }
        }

        fn sort(&mut self, direction: SortDirection) {
            let list = self.lists.get_mut_by_id(self.list_id).unwrap();
            list.set_card_sort(Some(CardSort {
                property_id: self.property_id,
                direction,
            }))
            .unwrap();
        }

        /// The names of the cards that the column `column_id` draws while
        /// `Dragged` is dragged to `destination`.
        fn shown(&self, column_id: u8, destination: Option<(u8, u16)>) -> Vec<&str> {
            let list = self.lists.get_by_id(self.list_id).unwrap();
            let dragged = DraggedCard {
                card: list
                    .get_card_by_id(self.source_id, self.dragged_id)
                    .unwrap(),
                source_id: self.source_id,
                destination,
            };
            let column = list.get_column_by_id(column_id).unwrap();

            preview_cards(list, column, Some(dragged))
                .into_iter()
                .map(Card::get_name)
                .collect()
        }
    }

    #[test]
    fn without_a_sort_the_cards_stand_by_place() {
        let board = Board::new(2);
        let target_id = board.target_id;

        assert_eq!(board.shown(target_id, None), ["Three", "Empty", "One"]);
        assert_eq!(
            board.shown(target_id, Some((target_id, 1))),
            ["Three", "Dragged", "Empty", "One"]
        );
    }

    #[test]
    fn a_sort_orders_the_cards_of_a_column() {
        let mut board = Board::new(2);

        board.sort(SortDirection::Ascending);

        assert_eq!(
            board.shown(board.target_id, None),
            ["Empty", "One", "Three"]
        );
    }

    #[test]
    fn a_card_dragged_from_another_column_stands_where_the_sort_puts_it() {
        let mut board = Board::new(2);
        board.sort(SortDirection::Ascending);
        let destination = Some((board.target_id, 3));

        assert_eq!(
            board.shown(board.target_id, destination),
            ["Empty", "One", "Dragged", "Three"]
        );
        assert!(board.shown(board.source_id, destination).is_empty());
    }

    #[test]
    fn among_equal_values_a_dragged_card_stands_after_the_cards_of_the_target() {
        let cases = [
            (
                SortDirection::Ascending,
                ["Empty", "One", "Dragged", "Three"],
            ),
            (
                SortDirection::Descending,
                ["Three", "One", "Dragged", "Empty"],
            ),
        ];

        for (direction, expected) in cases {
            let mut board = Board::new(1);
            board.sort(direction);
            let destination = Some((board.target_id, 3));

            let shown = board.shown(board.target_id, destination);

            assert_eq!(shown, expected, "{direction:?}");
        }
    }

    #[test]
    fn a_board_without_boxes_has_no_width() {
        assert_eq!(boxes_width(0), 0.0);
    }

    #[test]
    fn one_box_is_as_wide_as_a_column() {
        assert_eq!(boxes_width(1), style::BOARD_COLUMN_WIDTH);
    }

    #[test]
    fn gaps_are_only_between_boxes() {
        assert_eq!(
            boxes_width(3),
            3.0 * style::BOARD_COLUMN_WIDTH + 2.0 * style::BOARD_COLUMN_GAP
        );
    }
}
