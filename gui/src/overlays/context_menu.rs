// Copyright (c) 2026 naxemis
// AGPL 3.0

//! A menu opened with a right click, from
//! `mockups/src/overlays/ContextMenu.vue`. It does not know what it controls.

use iced::widget::{button, column, container, float, mouse_area, opaque, space, stack, text};
use iced::{Element, Length, Point, Rectangle, Vector, alignment, padding};

use crate::style::{self, Palette};

/// The look of an item.
#[derive(Debug, Clone, Copy)]
pub(crate) enum ItemKind {
    Normal,
    /// Marks a destructive action.
    // Remove the allow once a menu has such an item, in stage 3.
    #[allow(dead_code)]
    Danger,
}

/// The menu at `position`, over a transparent layer that covers the window.
///
/// Each item is `(label, kind, message)`, in display order. A click on the layer
/// emits `on_close`. The result is meant to be a layer of a `stack` that covers
/// the whole window.
pub(crate) fn view<'a, Message: Clone + 'a>(
    palette: Palette,
    items: impl IntoIterator<Item = (&'a str, ItemKind, Message)>,
    position: Point,
    on_close: Message,
) -> Element<'a, Message> {
    let layer = mouse_area(space().width(Length::Fill).height(Length::Fill))
        .on_press(on_close.clone())
        .on_right_press(on_close);

    let items = column(
        items
            .into_iter()
            .map(|(label, kind, message)| item(palette, label, kind, message)),
    );

    // The CSS box of the mockup counts the border outside the padding.
    let frame = container(items)
        .width(style::CONTEXT_MENU_WIDTH)
        .padding(style::CONTEXT_MENU_PADDING + style::BORDER_WIDTH)
        .style(move |_theme| style::context_menu::frame(palette));

    // `opaque` keeps a click on the frame from reaching the layer below.
    let menu =
        float(opaque(frame)).translate(move |bounds, window| translation(position, bounds, window));

    stack![opaque(layer), menu]
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
}

/// One row of the menu that emits `message` when clicked.
fn item<'a, Message: Clone + 'a>(
    palette: Palette,
    label: &'a str,
    kind: ItemKind,
    message: Message,
) -> Element<'a, Message> {
    let label = text(label)
        .size(style::FONT_SIZE_BODY)
        .wrapping(text::Wrapping::None);

    let content = container(label)
        .width(Length::Fill)
        .height(Length::Fill)
        .align_y(alignment::Vertical::Center)
        .clip(true);

    button(content)
        .width(Length::Fill)
        .height(style::ROW_HEIGHT)
        .padding(padding::horizontal(style::ROW_PADDING_X))
        .style(move |_theme, status| match kind {
            ItemKind::Normal => style::context_menu::item(palette, status),
            ItemKind::Danger => style::context_menu::danger_item(palette, status),
        })
        .on_press(message)
        .into()
}

/// How far to move the menu from `bounds`, its place in the layout, so that its
/// top left corner is at `position`, or as close as the window allows.
fn translation(position: Point, bounds: Rectangle, window: Rectangle) -> Vector {
    // `min` before `max`: a menu larger than the window stays at its top left.
    let x = position
        .x
        .min(window.x + window.width - bounds.width)
        .max(window.x);
    let y = position
        .y
        .min(window.y + window.height - bounds.height)
        .max(window.y);

    Vector::new(x - bounds.x, y - bounds.y)
}

#[cfg(test)]
mod tests {
    use iced::Size;

    use super::*;

    #[test]
    fn menu_stays_inside_the_window() {
        let window = Rectangle::with_size(Size::new(style::FRAME_WIDTH, style::FRAME_HEIGHT));
        let menu = Rectangle::with_size(Size::new(style::CONTEXT_MENU_WIDTH, style::ROW_HEIGHT));

        let inside = Point::new(style::ROW_HEIGHT, style::ROW_HEIGHT);
        assert_eq!(
            translation(inside, menu, window),
            Vector::new(inside.x, inside.y)
        );

        let corner = Point::new(window.width, window.height);
        assert_eq!(
            translation(corner, menu, window),
            Vector::new(window.width - menu.width, window.height - menu.height)
        );
    }
}
