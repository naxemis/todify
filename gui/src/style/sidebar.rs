// Copyright (c) 2026 naxemis
// AGPL 3.0

//! Sidebar styles: the list row and the separator of
//! `mockups/src/widgets/Sidebar.vue`.
//!
//! The rest of the sidebar uses styles from other modules:
//!
//! - the background: `style::container::sidebar`;
//! - the "Home" and "Settings" buttons, and the "×" button of a row:
//!   `style::button::secondary`.
//!
//! These belong to the layout, not the style, and are not handled here:
//!
//! - the row height: `ROW_HEIGHT`;
//! - the row padding: `ROW_PADDING_X` on the left and none on the right, because
//!   the "×" button brings its own;
//! - clipping the list name without an ellipsis;
//! - the scrolling area of the lists;
//! - `SIDEBAR_PADDING` and `SIDEBAR_ITEM_GAP`.

use iced::{
    Background, Border, border,
    widget::{button, container, rule},
};

use super::{Palette, ROW_RADIUS};

/// A list row: `.row` in `Sidebar.vue`, a button that holds the list name and a
/// "×" button.
///
/// A selected row has the `row_selected` background in every status, so
/// selection wins over hover. An unselected row has no background, and the
/// `row_hover` one on hover. `Pressed` looks like `Hovered`, and `Disabled`
/// looks like `Active`.
///
/// The row is `Hovered` also while the cursor is over its "×" button, which
/// matches `.row:hover` in CSS.
///
/// # Example
///
/// ```text
/// button(content).style(move |_theme, status| style::sidebar::row(palette, selected, status))
/// ```
pub fn row(palette: Palette, selected: bool, status: button::Status) -> button::Style {
    use button::Status::{Active, Disabled, Hovered, Pressed};

    // No `_` arm: a new status must not compile until it has a look.
    let background = match (selected, status) {
        (true, Active | Hovered | Pressed | Disabled) => Some(palette.row_selected),
        (false, Hovered | Pressed) => Some(palette.row_hover),
        (false, Active | Disabled) => None,
    };

    button::Style {
        background: background.map(Background::Color),
        text_color: palette.text,
        border: Border {
            radius: ROW_RADIUS.into(),
            ..Default::default()
        },
        ..Default::default()
    }
}

/// A separator line: `.separator` in `Sidebar.vue`.
///
/// It runs the full length and has no radius. A rule has no status, so it always
/// looks the same. The style holds no thickness: the widget passes `BORDER_WIDTH`
/// to `rule::horizontal`.
///
/// # Example
///
/// ```text
/// rule::horizontal(style::BORDER_WIDTH).style(move |_theme| style::sidebar::separator(palette))
/// ```
pub fn separator(palette: Palette) -> rule::Style {
    rule::Style {
        color: palette.separator,
        radius: border::Radius::default(),
        fill_mode: rule::FillMode::Full,
        // `rule::Style` has no `Default`, so take the value that the other styles
        // get from theirs. It follows the `crisp` feature of Iced.
        snap: container::Style::default().snap,
    }
}
