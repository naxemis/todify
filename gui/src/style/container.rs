// Copyright (c) 2026 naxemis
// AGPL 3.0

//! Container styles, one function per box of the mockups.
//!
//! The sources, in `mockups/src/`:
//!
//! - `gallery/SceneFrame.vue` and `style.css`: the window and the backdrop;
//! - `widgets/Sidebar.vue`: the sidebar;
//! - `widgets/Table.vue`: the board column, the card, their looks while dragged
//!   and the drop slots;
//! - `overlays/Dialog.vue`: the dialog;
//! - `overlays/Toast.vue`: the toast.
//!
//! A container has no status, so these functions take only the [`Palette`]:
//! `.style(move |_theme| style::container::card(palette))`.
//!
//! These belong to the layout, not the style, and are not handled here:
//!
//! - widths: `DIALOG_WIDTH`, `TOAST_MAX_WIDTH`, `BOARD_COLUMN_WIDTH` and
//!   `SIDEBAR_WIDTH`;
//! - padding and gaps;
//! - centering the dialog;
//! - the toast position: `TOAST_OFFSET`;
//! - `opaque` on the dialog layer, so the backdrop takes every click.

use iced::{Background, Border, widget::container};

use super::{
    BOARD_COLUMN_RADIUS, BORDER_WIDTH, CARD_RADIUS, DIALOG_RADIUS, Palette, TOAST_RADIUS,
    overlay_shadow,
};

/// The window itself: `.frame` in `SceneFrame.vue` and `body` in `style.css`.
///
/// It sets the text color, which the text widgets inside inherit.
pub fn window(palette: Palette) -> container::Style {
    container::Style {
        text_color: Some(palette.text),
        background: Some(Background::Color(palette.window)),
        ..Default::default()
    }
}

/// The background of the sidebar: `.sidebar` in `Sidebar.vue`.
pub fn sidebar(palette: Palette) -> container::Style {
    container::Style {
        background: Some(Background::Color(palette.sidebar)),
        ..Default::default()
    }
}

/// The box of a dialog: `.dialog` in `Dialog.vue`.
///
/// It sets the text color itself, because the dialog lies in its own `stack`
/// layer and inherits nothing from the window container.
pub fn dialog(palette: Palette) -> container::Style {
    container::Style {
        text_color: Some(palette.text),
        shadow: overlay_shadow(palette),
        ..outlined_box(palette, DIALOG_RADIUS)
    }
}

/// The box of a toast: `.toast` in `Toast.vue`.
///
/// It sets no text color: the title, the message and the "×" button each have
/// their own.
pub fn toast(palette: Palette) -> container::Style {
    container::Style {
        shadow: overlay_shadow(palette),
        ..outlined_box(palette, TOAST_RADIUS)
    }
}

/// Dims the screen under a dialog: `.layer-dialog` in `SceneFrame.vue`.
pub fn backdrop(palette: Palette) -> container::Style {
    container::Style {
        background: Some(Background::Color(palette.backdrop)),
        ..Default::default()
    }
}

/// A column of the kanban board: `.column` in `Table.vue`.
pub fn board_column(palette: Palette) -> container::Style {
    container::Style {
        background: Some(Background::Color(palette.panel)),
        border: Border {
            radius: BOARD_COLUMN_RADIUS.into(),
            ..Default::default()
        },
        ..Default::default()
    }
}

/// A card on a board column: `.card` in `Table.vue`.
pub fn card(palette: Palette) -> container::Style {
    container::Style {
        background: Some(Background::Color(palette.card)),
        border: Border {
            radius: CARD_RADIUS.into(),
            ..Default::default()
        },
        ..Default::default()
    }
}

/// The column being dragged: `.column.source` in `Table.vue`.
///
/// It sets no text color: the texts inside have their own.
pub fn board_column_drag_source(palette: Palette) -> container::Style {
    container::Style {
        background: Some(Background::Color(palette.drag_source_column)),
        ..board_column(palette)
    }
}

/// The card being dragged, and every card of a dragged column:
/// `.card.source` and `.column.source .card` in `Table.vue`.
pub fn card_drag_source(palette: Palette) -> container::Style {
    container::Style {
        background: Some(Background::Color(palette.drag_source_card)),
        ..card(palette)
    }
}

/// The place where the dragged column will land: `.column-slot` in `Table.vue`.
pub fn drop_slot_column(palette: Palette) -> container::Style {
    drop_slot(palette, BOARD_COLUMN_RADIUS)
}

/// The place where the dragged card will land: `.card-slot` in `Table.vue`.
pub fn drop_slot_card(palette: Palette) -> container::Style {
    drop_slot(palette, CARD_RADIUS)
}

/// An outline without a background, shared by [`drop_slot_column`] and
/// [`drop_slot_card`].
fn drop_slot(palette: Palette, radius: f32) -> container::Style {
    container::Style {
        border: Border {
            color: palette.border,
            width: BORDER_WIDTH,
            radius: radius.into(),
        },
        ..Default::default()
    }
}

/// A panel with an outline, shared by [`dialog`] and [`toast`].
fn outlined_box(palette: Palette, radius: f32) -> container::Style {
    container::Style {
        background: Some(Background::Color(palette.panel)),
        border: Border {
            color: palette.border,
            width: BORDER_WIDTH,
            radius: radius.into(),
        },
        ..Default::default()
    }
}
