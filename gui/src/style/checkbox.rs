// Copyright (c) 2026 naxemis
// AGPL 3.0

//! Checkbox style: a `checkbox`, from `mockups/src/widgets/Checkbox.vue`.
//!
//! These belong to the widget, not the style, and are not handled here: the side
//! of the box (`CHECKBOX_SIZE`), the gap before the label (`CHECKBOX_GAP`), and
//! the size and the wrapping of the label.

use iced::{Background, Border, widget::checkbox};

use super::{BORDER_WIDTH, CHECKBOX_RADIUS, Palette};

/// Every checkbox. Hover changes only the border color of the box.
pub fn standard(palette: Palette, status: checkbox::Status) -> checkbox::Style {
    // No `_` arm: a new status must not compile until it has a look.
    let border_color = match status {
        checkbox::Status::Active { .. } | checkbox::Status::Disabled { .. } => palette.border,
        checkbox::Status::Hovered { .. } => palette.text,
    };

    checkbox::Style {
        background: Background::Color(palette.panel),
        icon_color: palette.text,
        border: Border {
            color: border_color,
            width: BORDER_WIDTH,
            radius: CHECKBOX_RADIUS.into(),
        },
        text_color: Some(palette.text),
    }
}
