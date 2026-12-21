// Copyright (c) 2026 naxemis
// AGPL 3.0

//! The dialog that creates a card or edits one, from
//! `mockups/src/overlays/CardFormDialog.vue`.

use iced::widget::{column, text, text_editor, text_input};
use iced::{Element, widget};

use crate::app::{CardForm, CardFormMode, Message};
use crate::overlays::dialog;
use crate::style::{self, Palette};
use crate::widgets::button::Variant;

/// The name field, for the focus task.
#[expect(dead_code, reason = "Stage 4 focuses the field from App")]
pub(crate) const CARD_NAME_ID: widget::Id = widget::Id::new("card-name");

/// The dialog for `form` on its backdrop. It checks nothing: an empty name is
/// for the app to refuse.
#[expect(dead_code, reason = "Stage 4 adds the dialog to the window")]
pub(crate) fn view<'a>(palette: Palette, form: &'a CardForm) -> Element<'a, Message> {
    let (title, submit_label) = match form.mode {
        CardFormMode::Create(..) => ("New card", "Create"),
        CardFormMode::Edit(..) => ("Edit card", "Save"),
    };

    let fields = column![
        name_field(palette, &form.name),
        description_field(palette, form)
    ]
    .spacing(style::DIALOG_GAP);

    let frame = dialog::view(
        palette,
        title,
        fields.into(),
        [
            ("Cancel", Variant::Secondary, Message::CardFormCancelled),
            (submit_label, Variant::Primary, Message::CardFormSubmitted),
        ],
    );

    dialog::layer(palette, frame)
}

/// The single-line name field. Enter submits the form.
fn name_field<'a>(palette: Palette, name: &'a str) -> Element<'a, Message> {
    // `text_input` has no height, so the padding makes up the row height.
    let line = style::FONT_SIZE_BODY * style::LINE_HEIGHT;
    let padding_y = (style::ROW_HEIGHT - line) / 2.0;

    // `CARD_NAME_ID` is set here, so the focus task of the app finds the field.
    text_input("Card name", name)
        .id(CARD_NAME_ID)
        .size(style::FONT_SIZE_BODY)
        .line_height(text::LineHeight::Relative(style::LINE_HEIGHT))
        .padding([padding_y, style::ROW_PADDING_X + style::BORDER_WIDTH])
        .style(move |_theme, status| style::text_field::standard(palette, status))
        .on_input(Message::CardNameChanged)
        .on_submit(Message::CardFormSubmitted)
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
        .placeholder("Description")
        .height(style::TEXT_AREA_HEIGHT)
        .size(style::FONT_SIZE_BODY)
        .line_height(text::LineHeight::Relative(style::LINE_HEIGHT))
        .padding(padding)
        .wrapping(text::Wrapping::WordOrGlyph)
        .style(move |_theme, status| style::text_editor::standard(palette, status))
        .on_action(Message::CardDescriptionEdited)
        .into()
}
