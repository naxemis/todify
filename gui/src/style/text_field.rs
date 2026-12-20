// Copyright (c) 2026 naxemis
// AGPL 3.0

//! Text field style: a `text_input`, from `.field` in
//! `mockups/src/screens/Home.vue`.
//!
//! These belong to the widget, not the style, and are not handled here: the
//! height (`ROW_HEIGHT`), the padding (`ROW_PADDING_X`) and the text size.

use iced::{Background, Border, widget::text_input};

use super::{BORDER_WIDTH, Palette, TEXT_FIELD_RADIUS};

/// Every text field. Focus changes only the border color.
pub fn standard(palette: Palette, status: text_input::Status) -> text_input::Style {
    // No `_` arm: a new status must not compile until it has a look.
    let border_color = match status {
        text_input::Status::Active | text_input::Status::Hovered | text_input::Status::Disabled => {
            palette.border
        }
        text_input::Status::Focused { .. } => palette.text,
    };

    text_input::Style {
        background: Background::Color(palette.panel),
        border: Border {
            color: border_color,
            width: BORDER_WIDTH,
            radius: TEXT_FIELD_RADIUS.into(),
        },
        icon: palette.text_secondary,
        placeholder: palette.text_secondary,
        value: palette.text,
        selection: palette.row_selected,
    }
}
