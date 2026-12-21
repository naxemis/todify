// Copyright (c) 2026 naxemis
// AGPL 3.0

//! Text editor style: a multi-line `text_editor`, from `.area` in
//! `mockups/src/overlays/CardFormDialog.vue`. It looks like
//! [`super::text_field::standard`].
//!
//! These belong to the widget, not the style, and are not handled here: the
//! height (`TEXT_AREA_HEIGHT`), the padding (`TEXT_AREA_PADDING_Y` and
//! `ROW_PADDING_X`), the text size and the wrapping.

use iced::{Background, Border, widget::text_editor};

use super::{BORDER_WIDTH, Palette, TEXT_FIELD_RADIUS};

/// Every multi-line text field. Focus changes only the border color.
pub fn standard(palette: Palette, status: text_editor::Status) -> text_editor::Style {
    // No `_` arm: a new status must not compile until it has a look.
    let border_color = match status {
        text_editor::Status::Active
        | text_editor::Status::Hovered
        | text_editor::Status::Disabled => palette.border,
        text_editor::Status::Focused { .. } => palette.text,
    };

    text_editor::Style {
        background: Background::Color(palette.panel),
        border: Border {
            color: border_color,
            width: BORDER_WIDTH,
            radius: TEXT_FIELD_RADIUS.into(),
        },
        placeholder: palette.text_secondary,
        value: palette.text,
        selection: palette.row_selected,
    }
}
