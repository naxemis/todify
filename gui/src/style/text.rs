// Copyright (c) 2026 naxemis
// AGPL 3.0

//! Text styles: the text colors of the mockups other than the main one.
//!
//! There is no style for the main text. It inherits `text` from the containers
//! that set it, `style::container::window` and `style::container::dialog`.
//!
//! A text has no status, so these functions take only the [`Palette`]:
//! `.style(move |_theme| style::text::secondary(palette))`.
//!
//! These belong to the widget, not the style, and are not handled here: the
//! size, the weight and the wrapping.

use iced::widget::text;

use super::Palette;

/// Secondary text: captions, empty states ("No lists yet", "No cards"), board
/// column names, card descriptions and the toast message.
pub fn secondary(palette: Palette) -> text::Style {
    text::Style {
        color: Some(palette.text_secondary),
    }
}

/// Every text of a dragged column or card: the `.source` rules in `Table.vue`.
pub fn drag_source(palette: Palette) -> text::Style {
    text::Style {
        color: Some(palette.drag_source_text),
    }
}

/// The warning title of a toast: `Toast.vue`.
pub fn toast_title(palette: Palette) -> text::Style {
    text::Style {
        color: Some(palette.toast_title),
    }
}

/// Why a dialog did not accept what was typed: `.error` in
/// `PropertyFormDialog.vue`. It takes the text color of the danger button, which
/// has enough contrast on a panel in every theme.
pub fn error(palette: Palette) -> text::Style {
    text::Style {
        color: Some(palette.danger_button_text),
    }
}

/// The read-only mode indicator in a screen header.
pub fn read_only(palette: Palette) -> text::Style {
    text::Style {
        color: Some(palette.read_only),
    }
}
