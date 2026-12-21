// Copyright (c) 2026 naxemis
// AGPL 3.0

//! The dialog that names a new column or renames one, from
//! `mockups/src/overlays/ColumnNameDialog.vue`.

use iced::widget::{text, text_input};
use iced::{Element, widget};

use crate::app::{ColumnForm, ColumnFormMode, Message};
use crate::overlays::dialog;
use crate::style::{self, Palette};
use crate::widgets::button::Variant;

/// The name field, for the focus task.
// todo(app): Remove the allow in feat/gui-columns stage 4.
#[allow(dead_code)]
pub(crate) const COLUMN_NAME_ID: widget::Id = widget::Id::new("column-name");

/// The dialog for `form` on its backdrop. It checks nothing: an empty name is
/// for the app to refuse.
// todo(app): Remove the allow in feat/gui-columns stage 4.
#[allow(dead_code)]
pub(crate) fn view<'a>(palette: Palette, form: &'a ColumnForm) -> Element<'a, Message> {
    let (title, submit_label) = match form.mode {
        ColumnFormMode::Create(_) => ("New column", "Create"),
        ColumnFormMode::Rename(..) => ("Rename column", "Rename"),
    };

    // `text_input` has no height, so the padding makes up the row height.
    let line = style::FONT_SIZE_BODY * style::LINE_HEIGHT;
    let padding_y = (style::ROW_HEIGHT - line) / 2.0;

    let field = text_input("Column name", &form.name)
        .id(COLUMN_NAME_ID)
        .size(style::FONT_SIZE_BODY)
        .line_height(text::LineHeight::Relative(style::LINE_HEIGHT))
        .padding([padding_y, style::ROW_PADDING_X + style::BORDER_WIDTH])
        .style(move |_theme, status| style::text_field::standard(palette, status))
        .on_input(Message::ColumnNameChanged)
        .on_submit(Message::ColumnFormSubmitted);

    let frame = dialog::view(
        palette,
        title,
        field.into(),
        [
            ("Cancel", Variant::Secondary, Message::ColumnFormCancelled),
            (submit_label, Variant::Primary, Message::ColumnFormSubmitted),
        ],
    );

    dialog::layer(palette, frame)
}
