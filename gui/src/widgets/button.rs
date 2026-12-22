// Copyright (c) 2026 naxemis
// AGPL 3.0

//! The shared button with a text label, from `mockups/src/widgets/Button.vue`.

use iced::widget::{Text, button, text};
use iced::{Element, Length};

use crate::style::{self, Palette};

/// The look of a button.
#[derive(Debug, Clone, Copy)]
pub(crate) enum Variant {
    Primary,
    Secondary,
    /// [`Variant::Secondary`] on a dragged column.
    SecondaryDragSource,
    /// For destructive actions.
    Danger,
}

/// The height of the button: one line of its label and the vertical padding.
pub(crate) const HEIGHT: f32 =
    style::FONT_SIZE_BODY * style::LINE_HEIGHT + 2.0 * style::BUTTON_PADDING_Y;

/// A button that emits `on_press`. With `fill` it takes the full width of its
/// parent and the label is aligned to the left.
pub(crate) fn view<'a, Message: Clone + 'a>(
    palette: Palette,
    variant: Variant,
    label: &'a str,
    fill: bool,
    on_press: Message,
) -> Element<'a, Message> {
    let width = if fill { Length::Fill } else { Length::Shrink };

    button(label_text(label))
        .width(width)
        .padding([style::BUTTON_PADDING_Y, style::BUTTON_PADDING_X])
        .style(move |_theme, status| match variant {
            Variant::Primary => style::button::primary(palette, status),
            Variant::Secondary => style::button::secondary(palette, status),
            Variant::SecondaryDragSource => style::button::secondary_drag_source(palette, status),
            Variant::Danger => style::button::danger(palette, status),
        })
        .on_press(on_press)
        .into()
}

/// A secondary button without padding: its label is a plain line of text.
pub(crate) fn compact<'a, Message: Clone + 'a>(
    palette: Palette,
    label: &'a str,
    on_press: Message,
) -> Element<'a, Message> {
    button(label_text(label))
        .padding(0)
        .style(move |_theme, status| style::button::secondary(palette, status))
        .on_press(on_press)
        .into()
}

/// The label of a button: one line that never wraps.
fn label_text(label: &str) -> Text<'_> {
    text(label)
        .size(style::FONT_SIZE_BODY)
        .line_height(text::LineHeight::Relative(style::LINE_HEIGHT))
        .wrapping(text::Wrapping::None)
}
