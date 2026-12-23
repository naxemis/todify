// Copyright (c) 2026 naxemis
// AGPL 3.0

//! The dialog that creates a property of a list or edits one, from
//! `mockups/src/overlays/PropertyFormDialog.vue`.

use iced::widget::{column, text, text_input};
use iced::{Element, Length, widget};

use crate::app::{Message, PropertyForm, PropertyFormMode};
use crate::overlays::dialog;
use crate::style::{self, Palette};
use crate::widgets::button::Variant;
use crate::widgets::dropdown;
use crate::widgets::property::{KindOption, kind_label};

/// The name field, for the focus task.
pub(crate) const PROPERTY_NAME_ID: widget::Id = widget::Id::new("property-name");

/// The dialog for `form` on its backdrop. It checks nothing: an empty name is
/// for the app to refuse.
pub(crate) fn view<'a>(palette: Palette, form: &'a PropertyForm) -> Element<'a, Message> {
    let (title, submit_label) = match form.mode {
        PropertyFormMode::Create => ("New property", "Create"),
        PropertyFormMode::Edit(_) => ("Edit property", "Save"),
    };

    let fields = column![name_field(palette, &form.name), type_field(palette, form)]
        .spacing(style::DIALOG_GAP);

    let frame = dialog::view(
        palette,
        title,
        fields.into(),
        [
            ("Cancel", Variant::Secondary, Message::PropertyFormCancelled),
            (
                submit_label,
                Variant::Primary,
                Message::PropertyFormSubmitted,
            ),
        ],
    );

    dialog::layer(palette, frame)
}

/// The single-line name field. Enter submits the form.
fn name_field<'a>(palette: Palette, name: &'a str) -> Element<'a, Message> {
    // `text_input` has no height, so the padding makes up the row height.
    let line = style::FONT_SIZE_BODY * style::LINE_HEIGHT;
    let padding_y = (style::ROW_HEIGHT - line) / 2.0;

    text_input("Property name", name)
        .id(PROPERTY_NAME_ID)
        .size(style::FONT_SIZE_BODY)
        .line_height(text::LineHeight::Relative(style::LINE_HEIGHT))
        .padding([padding_y, style::ROW_PADDING_X + style::BORDER_WIDTH])
        .style(move |_theme, status| style::text_field::standard(palette, status))
        .on_input(Message::PropertyNameChanged)
        .on_submit(Message::PropertyFormSubmitted)
        .into()
}

/// The type under its label: a dropdown while creating, plain text while
/// editing, because the type of a property never changes.
fn type_field<'a>(palette: Palette, form: &'a PropertyForm) -> Element<'a, Message> {
    let label = text("Type")
        .size(style::FONT_SIZE_CAPTION)
        .font(style::FONT_SEMIBOLD)
        .style(move |_theme| style::text::secondary(palette));

    let kind: Element<'a, Message> = match form.mode {
        PropertyFormMode::Create => dropdown::view(
            palette,
            KindOption::ALL,
            Some(KindOption(form.kind)),
            |option| Message::PropertyKindSelected(option.0),
            Length::Fill,
        ),
        PropertyFormMode::Edit(_) => text(kind_label(form.kind))
            .size(style::FONT_SIZE_BODY)
            .into(),
    };

    column![label, kind].spacing(style::FIELD_LABEL_GAP).into()
}
