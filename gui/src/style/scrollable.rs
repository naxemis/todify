// Copyright (c) 2026 naxemis
// AGPL 3.0

//! Scrollable style: the scrollbars of a `scrollable`.
//!
//! In the mockups the browser scrollbar stands in for it, see `scrollbar-color`
//! in `mockups/src/style.css`: a `border` scroller on a transparent rail, with no
//! separate hover color.
//!
//! The scroller has no radius and no border, because no token describes one.
//!
//! These belong to the widget, not the style, and are not handled here:
//!
//! - the scrollbar width;
//! - the scrollbar placement, over the content or beside it.

use iced::{
    Background, Border,
    border::Radius,
    widget::{container, scrollable},
};

use super::{BORDER_WIDTH, Palette, overlay_shadow};

/// Every scrollable area. It looks the same in every status.
///
/// The background comes from the parent, so the container of the scrollable has
/// none.
///
/// The mockups do not define the auto-scroll overlay, shown while scrolling with
/// the middle mouse button. Its look is built from existing values only.
///
/// # Example
///
/// ```text
/// scrollable(content).style(move |_theme, status| style::scrollable::standard(palette, status))
/// ```
pub fn standard(palette: Palette, _status: scrollable::Status) -> scrollable::Style {
    let rail = rail(palette);

    scrollable::Style {
        container: container::Style::default(),
        vertical_rail: rail,
        horizontal_rail: rail,
        gap: None,
        // Not defined by the mockups.
        auto_scroll: scrollable::AutoScroll {
            background: Background::Color(palette.panel),
            border: Border {
                color: palette.border,
                width: BORDER_WIDTH,
                radius: Radius::default(),
            },
            shadow: overlay_shadow(palette),
            icon: palette.text,
        },
    }
}

/// The scrollbar of one direction: an invisible rail with a visible scroller.
fn rail(palette: Palette) -> scrollable::Rail {
    scrollable::Rail {
        background: None,
        border: Border::default(),
        scroller: scrollable::Scroller {
            background: Background::Color(palette.border),
            border: Border::default(),
        },
    }
}
