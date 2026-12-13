// Copyright (c) 2026 naxemis
// AGPL 3.0

//! Dropdown styles: the field and the menu of a `pick_list`, from
//! `mockups/src/widgets/Dropdown.vue`.
//!
//! These belong to the layout, not the style, and are not handled here:
//!
//! - `DROPDOWN_WIDTH`: `width(DROPDOWN_WIDTH)`; the menu takes the width of the
//!   field;
//! - `ROW_HEIGHT`, the height of the field and of an option: `padding`, with the
//!   vertical part equal to half of what `ROW_HEIGHT` leaves around one line of
//!   text. Keep the default line height: `text_line_height` changes only the
//!   field, because `pick_list` does not pass it to its menu;
//! - `ROW_PADDING_X`: the horizontal part of the same `padding`, which the field
//!   and the options share;
//! - `DROPDOWN_HANDLE_GAP`: no counterpart. `handle` chooses the icon and its
//!   size, and the icon is placed at the right padding, whatever the label does;
//! - clipping a label without an ellipsis: no counterpart. The menu clips its
//!   options by itself, but a label too long for the field wraps.
//!
//! Known limitation: when there is more room above the field than below, Iced
//! opens the menu above it. The square corners are then on the wrong sides,
//! because `menu_style` does not know the direction.

use iced::{Background, Border, border, overlay::menu, widget::pick_list};

use super::{BORDER_WIDTH, DROPDOWN_RADIUS, Palette, overlay_shadow};

/// The field: `.field` in `Dropdown.vue`.
///
/// It has no hover look, so `Hovered` looks like `Active`. While the menu is
/// open, the bottom corners are square to join it.
///
/// # Example
///
/// ```text
/// pick_list(options, selected, Message::Selected)
///     .style(move |_theme, status| style::dropdown::field(palette, status))
///     .menu_style(move |_theme| style::dropdown::menu(palette))
/// ```
pub fn field(palette: Palette, status: pick_list::Status) -> pick_list::Style {
    // No `_` arm: a new status must not compile until it has a look.
    let radius = match status {
        pick_list::Status::Active | pick_list::Status::Hovered => border::radius(DROPDOWN_RADIUS),
        pick_list::Status::Opened { .. } => border::top(DROPDOWN_RADIUS),
    };

    pick_list::Style {
        text_color: palette.text,
        placeholder_color: palette.text_secondary,
        handle_color: palette.text_secondary,
        background: Background::Color(palette.panel),
        border: Border {
            color: palette.border,
            width: BORDER_WIDTH,
            radius,
        },
    }
}

/// The menu under the field: `.menu` and `.option` in `Dropdown.vue`.
///
/// The top corners are square to join the field. Iced highlights one option at a
/// time: the selected one when the menu opens, then the one under the cursor.
///
/// # Example
///
/// ```text
/// pick_list(options, selected, Message::Selected)
///     .style(move |_theme, status| style::dropdown::field(palette, status))
///     .menu_style(move |_theme| style::dropdown::menu(palette))
/// ```
pub fn menu(palette: Palette) -> menu::Style {
    menu::Style {
        background: Background::Color(palette.panel),
        border: Border {
            color: palette.border,
            width: BORDER_WIDTH,
            radius: border::bottom(DROPDOWN_RADIUS),
        },
        text_color: palette.text,
        selected_text_color: palette.text,
        selected_background: Background::Color(palette.row_selected),
        shadow: overlay_shadow(palette),
    }
}
