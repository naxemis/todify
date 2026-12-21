// Copyright (c) 2026 naxemis
// AGPL 3.0

//! Context menu styles: the frame and the item of
//! `mockups/src/overlays/ContextMenu.vue`.
//!
//! Both set the text color themselves: a floating menu is drawn as an overlay
//! and does not inherit the text color of the window container.

use iced::{
    Background, Border, Color,
    widget::{button, container},
};

use super::{BORDER_WIDTH, CONTEXT_MENU_RADIUS, Palette, ROW_RADIUS, overlay_shadow};

/// The box of the menu: `.menu`.
pub fn frame(palette: Palette) -> container::Style {
    container::Style {
        text_color: Some(palette.text),
        background: Some(Background::Color(palette.panel)),
        border: Border {
            color: palette.border,
            width: BORDER_WIDTH,
            radius: CONTEXT_MENU_RADIUS.into(),
        },
        shadow: overlay_shadow(palette),
        ..Default::default()
    }
}

/// An item of the menu: `.item`, a button with a background only under the
/// cursor.
pub fn item(palette: Palette, status: button::Status) -> button::Style {
    row(palette, palette.text, status)
}

/// An item with a destructive action: `.item.danger`. Only the text color
/// differs from [`item`].
pub fn danger_item(palette: Palette, status: button::Status) -> button::Style {
    row(palette, palette.danger_button_text, status)
}

/// The look shared by [`item`] and [`danger_item`].
fn row(palette: Palette, text_color: Color, status: button::Status) -> button::Style {
    // No `_` arm: a new status must not compile until it has a look.
    let background = match status {
        button::Status::Active | button::Status::Disabled => None,
        button::Status::Hovered | button::Status::Pressed => Some(palette.row_selected),
    };

    button::Style {
        background: background.map(Background::Color),
        text_color,
        border: Border {
            radius: ROW_RADIUS.into(),
            ..Default::default()
        },
        ..Default::default()
    }
}
