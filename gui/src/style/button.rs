// Copyright (c) 2026 naxemis
// AGPL 3.0

//! Button styles, one function per variant of `mockups/src/widgets/Button.vue`,
//! and the dimmed "Add card" of a dragged column from
//! `mockups/src/widgets/Table.vue`.
//!
//! Every variant has the radius [`BUTTON_RADIUS`], no border and no shadow.
//!
//! These belong to the widget, not the style, and are not handled here:
//!
//! - padding: `BUTTON_PADDING_Y` and `BUTTON_PADDING_X`;
//! - `fill`: `width(Length::Fill)`;
//! - `compact`: `padding(0)`;
//! - the label, which stays on one line.

use iced::{Background, Border, Color, widget::button};

use super::{BUTTON_RADIUS, Palette};

/// The `primary` variant of `Button.vue`: a filled button, the default one.
///
/// On hover only the background changes, from `primary_button` to
/// `primary_button_hover`. `Pressed` looks like `Hovered`, and `Disabled` looks
/// like `Active`.
///
/// # Example
///
/// ```text
/// button("Save").style(move |_theme, status| style::button::primary(palette, status))
/// ```
pub fn primary(palette: Palette, status: button::Status) -> button::Style {
    filled(
        palette.primary_button,
        palette.primary_button_hover,
        palette.primary_button_text,
        status,
    )
}

/// The `secondary` variant of `Button.vue`: a button that is only its label, e.g.
/// Cancel.
///
/// It never has a background. On hover only the text color changes, from
/// `secondary_button_text` to `secondary_button_text_hover`. `Pressed` looks
/// like `Hovered`, and `Disabled` looks like `Active`.
///
/// # Example
///
/// ```text
/// button("Cancel").style(move |_theme, status| style::button::secondary(palette, status))
/// ```
pub fn secondary(palette: Palette, status: button::Status) -> button::Style {
    // No `_` arm: a new status must not compile until it has a look.
    let text_color = match status {
        button::Status::Active | button::Status::Disabled => palette.secondary_button_text,
        button::Status::Hovered | button::Status::Pressed => palette.secondary_button_text_hover,
    };

    button::Style {
        background: None,
        text_color,
        border: Border {
            radius: BUTTON_RADIUS.into(),
            ..Default::default()
        },
        ..Default::default()
    }
}

/// [`secondary`] on a dragged column: `.column.source .add` in `Table.vue`.
///
/// The text keeps `drag_source_text` in every status.
pub fn secondary_drag_source(palette: Palette, status: button::Status) -> button::Style {
    button::Style {
        text_color: palette.drag_source_text,
        ..secondary(palette, status)
    }
}

/// The `danger` variant of `Button.vue`: a filled button for destructive
/// actions, e.g. Delete.
///
/// On hover only the background changes, from `danger_button` to
/// `danger_button_hover`. `Pressed` looks like `Hovered`, and `Disabled` looks
/// like `Active`.
///
/// # Example
///
/// ```text
/// button("Delete").style(move |_theme, status| style::button::danger(palette, status))
/// ```
pub fn danger(palette: Palette, status: button::Status) -> button::Style {
    filled(
        palette.danger_button,
        palette.danger_button_hover,
        palette.danger_button_text,
        status,
    )
}

/// A button with a background that changes on hover, shared by [`primary`] and
/// [`danger`].
fn filled(rest: Color, hover: Color, text_color: Color, status: button::Status) -> button::Style {
    // No `_` arm: a new status must not compile until it has a look.
    let background = match status {
        button::Status::Active | button::Status::Disabled => rest,
        button::Status::Hovered | button::Status::Pressed => hover,
    };

    button::Style {
        background: Some(Background::Color(background)),
        text_color,
        border: Border {
            radius: BUTTON_RADIUS.into(),
            ..Default::default()
        },
        ..Default::default()
    }
}
