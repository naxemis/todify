// Copyright (c) 2026 naxemis
// AGPL 3.0

//! The dialog that creates a property of a list or edits one, from
//! `mockups/src/overlays/PropertyFormDialog.vue`.

use iced::widget::{TextInput, column, row, stack, text, text_input};
use iced::{Element, Length, alignment, widget};
use todify_core::models::property::{OptionDraft, PropertyKind};

use crate::app::{Message, PropertyForm, PropertyFormMode};
use crate::locale::texts;
use crate::overlays::dialog;
use crate::style::{self, Palette};
use crate::widgets::button::{self, Variant};
use crate::widgets::dropdown;
use crate::widgets::property::{KindOption, kind_label, options_error_text};

/// The name field, for the focus task.
pub(crate) const PROPERTY_NAME_ID: widget::Id = widget::Id::new("property-name");

/// The name field of the option at `index`, for the focus task.
pub(crate) fn option_name_id(index: usize) -> widget::Id {
    widget::Id::from(format!("property-option-{index}"))
}

/// The dialog for `form` on its backdrop. It checks nothing: what core rejects
/// comes back in `form.error`.
pub(crate) fn view<'a>(palette: Palette, form: &'a PropertyForm) -> Element<'a, Message> {
    let catalog = texts();
    let actions = &catalog.actions;
    let (title, submit_label) = match form.mode {
        PropertyFormMode::Create => (&catalog.property_form.create_title, &actions.create),
        PropertyFormMode::Edit(_) => (&catalog.property_form.edit_title, &actions.save),
    };

    let mut fields = column![name_field(palette, &form.name), type_field(palette, form)]
        .spacing(style::DIALOG_GAP);

    if form.kind == PropertyKind::Choice {
        fields = fields.extend(
            form.options
                .iter()
                .enumerate()
                .map(|(index, option)| option_row(palette, index, option)),
        );

        if let Some(message) = form.error.as_ref().and_then(options_error_text) {
            let error = text(message)
                .size(style::FONT_SIZE_CAPTION)
                .style(move |_theme| style::text::error(palette));

            fields = fields.push(error);
        }

        fields = fields.push(button::view(
            palette,
            Variant::Secondary,
            &catalog.property_form.add_option,
            true,
            Message::PropertyOptionAdded,
        ));
    }

    let frame = dialog::view(
        palette,
        title,
        fields.into(),
        [
            (
                actions.cancel.as_str(),
                Variant::Secondary,
                Message::PropertyFormCancelled,
            ),
            (
                submit_label.as_str(),
                Variant::Primary,
                Message::PropertyFormSubmitted,
            ),
        ],
    );

    // Iced keeps the state of a widget, such as a scroll, by its place in the
    // tree. The `stack` sets this dialog one level deeper than the Properties
    // dialog, so neither of the two opens scrolled as the other one was.
    stack![dialog::layer(palette, frame)].into()
}

/// A single-line field as tall as a row. Enter submits the form.
fn field<'a>(palette: Palette, placeholder: &str, value: &str) -> TextInput<'a, Message> {
    // `text_input` has no height, so the padding makes up the row height.
    let line = style::FONT_SIZE_BODY * style::LINE_HEIGHT;
    let padding_y = (style::ROW_HEIGHT - line) / 2.0;

    text_input(placeholder, value)
        .size(style::FONT_SIZE_BODY)
        .line_height(text::LineHeight::Relative(style::LINE_HEIGHT))
        .padding([padding_y, style::ROW_PADDING_X + style::BORDER_WIDTH])
        .style(move |_theme, status| style::text_field::standard(palette, status))
        .on_submit(Message::PropertyFormSubmitted)
}

/// The name of the property.
fn name_field<'a>(palette: Palette, name: &str) -> Element<'a, Message> {
    field(palette, &texts().property_form.name_placeholder, name)
        .id(PROPERTY_NAME_ID)
        .on_input(Message::PropertyNameChanged)
        .into()
}

/// The name of one option, "↑", "↓" and "×". The buttons stay enabled at the
/// ends; the app ignores a move past them.
fn option_row<'a>(palette: Palette, index: usize, option: &OptionDraft) -> Element<'a, Message> {
    let name = field(
        palette,
        &texts().property_form.option_placeholder,
        &option.name,
    )
    .id(option_name_id(index))
    .on_input(move |name| Message::PropertyOptionNameChanged(index, name));

    let action = |label: &'static str, message: Message| {
        button::view(palette, Variant::Secondary, label, false, message)
    };

    row![
        name,
        action("↑", Message::PropertyOptionMovedUp(index)),
        action("↓", Message::PropertyOptionMovedDown(index)),
        action("×", Message::PropertyOptionRemoved(index)),
    ]
    .spacing(style::BUTTON_GAP)
    .align_y(alignment::Vertical::Center)
    .into()
}

/// The type under its label: a dropdown while creating, plain text while
/// editing, because the type of a property never changes.
fn type_field<'a>(palette: Palette, form: &'a PropertyForm) -> Element<'a, Message> {
    let label = text(&texts().property_form.type_label)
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
