// Copyright (c) 2026 naxemis
// AGPL 3.0

//! The dialog that creates a card or edits one, from
//! `mockups/src/overlays/CardFormDialog.vue`.

use iced::widget::{TextInput, column, text, text_editor, text_input};
use iced::{Element, Length, widget};
use todify_core::models::property::{Property, PropertyKind};

use crate::app::{CardForm, CardFormMode, FieldValue, Message, PropertyField};
use crate::locale::texts;
use crate::overlays::dialog;
use crate::style::{self, Palette};
use crate::widgets::button::Variant;
use crate::widgets::property::{ValueEntry, value_error_text};
use crate::widgets::{checkbox, dropdown};

/// The name field, for the focus task.
pub(crate) const CARD_NAME_ID: widget::Id = widget::Id::new("card-name");

/// The dialog for `form` on its backdrop, with a field for each of the
/// `properties` of the list, in their order. It checks nothing: an empty name is
/// for the app to refuse, and what is wrong in a field comes back in its error.
pub(crate) fn view<'a>(
    palette: Palette,
    form: &'a CardForm,
    properties: Vec<&'a Property>,
) -> Element<'a, Message> {
    let catalog = texts();
    let actions = &catalog.actions;
    let (title, submit_label) = match form.mode {
        CardFormMode::Create(..) => (&catalog.card_form.create_title, &actions.create),
        CardFormMode::Edit(..) => (&catalog.card_form.edit_title, &actions.save),
    };

    let property_fields = properties.into_iter().filter_map(|property| {
        let field = form.fields.get(&property.get_id())?;

        Some(property_field(palette, property, field))
    });
    let fields = column![
        name_field(palette, &form.name),
        description_field(palette, form)
    ]
    .extend(property_fields)
    .spacing(style::DIALOG_GAP);

    let frame = dialog::view(
        palette,
        title,
        fields.into(),
        [
            (
                actions.cancel.as_str(),
                Variant::Secondary,
                Message::CardFormCancelled,
            ),
            (
                submit_label.as_str(),
                Variant::Primary,
                Message::CardFormSubmitted,
            ),
        ],
    );

    dialog::layer(palette, frame)
}

/// A single-line field as tall as a row. Enter submits the form.
fn input<'a>(palette: Palette, placeholder: &str, value: &str) -> TextInput<'a, Message> {
    // `text_input` has no height, so the padding makes up the row height.
    let line = style::FONT_SIZE_BODY * style::LINE_HEIGHT;
    let padding_y = (style::ROW_HEIGHT - line) / 2.0;

    text_input(placeholder, value)
        .size(style::FONT_SIZE_BODY)
        .line_height(text::LineHeight::Relative(style::LINE_HEIGHT))
        .padding([padding_y, style::ROW_PADDING_X + style::BORDER_WIDTH])
        .style(move |_theme, status| style::text_field::standard(palette, status))
        .on_submit(Message::CardFormSubmitted)
}

/// The name of the card.
fn name_field<'a>(palette: Palette, name: &str) -> Element<'a, Message> {
    // `CARD_NAME_ID` is set here, so the focus task of the app finds the field.
    input(palette, &texts().card_form.name_placeholder, name)
        .id(CARD_NAME_ID)
        .on_input(Message::CardNameChanged)
        .into()
}

/// The multi-line description field, of a fixed height. Enter starts a new
/// line, and a longer text scrolls inside the field.
fn description_field<'a>(palette: Palette, form: &'a CardForm) -> Element<'a, Message> {
    // The CSS box of the mockup counts the border outside the padding.
    let padding = [
        style::TEXT_AREA_PADDING_Y + style::BORDER_WIDTH,
        style::ROW_PADDING_X + style::BORDER_WIDTH,
    ];

    // The width is `Fill` by default.
    text_editor(&form.description)
        .placeholder(&texts().card_form.description_placeholder)
        .height(style::TEXT_AREA_HEIGHT)
        .size(style::FONT_SIZE_BODY)
        .line_height(text::LineHeight::Relative(style::LINE_HEIGHT))
        .padding(padding)
        .wrapping(text::Wrapping::WordOrGlyph)
        .style(move |_theme, status| style::text_editor::standard(palette, status))
        .on_action(Message::CardDescriptionEdited)
        .into()
}

/// The field of one property: its name above a text field or a dropdown, or a
/// checkbox with the name beside it. Under it, why the last submit rejected it.
fn property_field<'a>(
    palette: Palette,
    property: &'a Property,
    field: &'a PropertyField,
) -> Element<'a, Message> {
    let id = property.get_id();
    let label = || {
        text(property.get_name())
            .size(style::FONT_SIZE_CAPTION)
            .font(style::FONT_SEMIBOLD)
            .wrapping(text::Wrapping::WordOrGlyph)
            .style(move |_theme| style::text::secondary(palette))
    };

    let mut content = match &field.value {
        FieldValue::Text(value) => {
            let placeholder = if property.get_kind() == PropertyKind::Date {
                texts().card_form.date_placeholder.as_str()
            } else {
                ""
            };
            let input = input(palette, placeholder, value)
                .on_input(move |text| Message::CardPropertyChanged(id, FieldValue::Text(text)));

            column![label(), input]
        }
        FieldValue::Priority(_) => column![
            label(),
            value_dropdown(palette, id, ValueEntry::priorities(), &field.value)
        ],
        FieldValue::Choice(_) => column![
            label(),
            value_dropdown(palette, id, ValueEntry::options(property), &field.value)
        ],
        FieldValue::Checked(checked) => column![checkbox::view(
            palette,
            property.get_name(),
            *checked,
            move |checked| Message::CardPropertyChanged(id, FieldValue::Checked(checked)),
        )],
    };

    if let Some(message) = field.error.as_ref().and_then(value_error_text) {
        let error = text(message)
            .size(style::FONT_SIZE_CAPTION)
            .style(move |_theme| style::text::error(palette));

        content = content.push(error);
    }

    content.spacing(style::FIELD_LABEL_GAP).into()
}

/// A dropdown over the full width with `entries`, the one that holds `value`
/// selected.
fn value_dropdown<'a>(
    palette: Palette,
    property_id: u16,
    entries: Vec<ValueEntry<'a>>,
    value: &FieldValue,
) -> Element<'a, Message> {
    // The first entry is "None", which also stands in for a value that no entry
    // holds.
    let selected = entries
        .iter()
        .find(|entry| entry.value == *value)
        .or(entries.first())
        .cloned();

    dropdown::view(
        palette,
        entries,
        selected,
        move |entry: ValueEntry<'a>| Message::CardPropertyChanged(property_id, entry.value),
        Length::Fill,
    )
}
