// Copyright (c) 2026 naxemis
// AGPL 3.0

//! The drop-down list, from `mockups/src/widgets/Dropdown.vue`: a `pick_list`
//! that keeps its open state itself and only emits the chosen option.

use std::borrow::Borrow;

use iced::widget::pick_list;
use iced::{Element, Length};

use crate::style::{self, Palette};

/// Half of what `ROW_HEIGHT` leaves around one line of text, so the field and
/// each option are as tall as a row. The line height stays the default of Iced:
/// see the header of `style::dropdown`.
const PADDING_Y: f32 = (style::ROW_HEIGHT - style::FONT_SIZE_BODY * style::LINE_HEIGHT) / 2.0;

/// A field with `selected` and, when open, a menu with `options` in their order.
/// The field and the menu are `width` wide. A click on an option emits
/// `on_select` with it, also when it is the selected one. The label of an option
/// is its `to_string`.
pub(crate) fn view<'a, T, Message>(
    palette: Palette,
    options: impl Borrow<[T]> + 'a,
    selected: Option<T>,
    on_select: impl Fn(T) -> Message + 'a,
    width: impl Into<Length>,
) -> Element<'a, Message>
where
    T: ToString + PartialEq + Clone + 'a,
    Message: Clone + 'a,
{
    pick_list(options, selected, on_select)
        .width(width)
        .padding([PADDING_Y, style::ROW_PADDING_X])
        .text_size(style::FONT_SIZE_BODY)
        // Without a size the arrow takes the default text size of Iced.
        .handle(pick_list::Handle::Arrow {
            size: Some(style::FONT_SIZE_BODY.into()),
        })
        .style(move |_theme, status| style::dropdown::field(palette, status))
        .menu_style(move |_theme| style::dropdown::menu(palette))
        .into()
}
