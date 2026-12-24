// Copyright (c) 2026 naxemis
// AGPL 3.0

//! The dialog that names a new list or renames one, from
//! `mockups/src/overlays/ListNameDialog.vue`.

use iced::widget::{text, text_input};
use iced::{Element, widget};

use crate::app::{ListForm, ListFormMode, Message};
use crate::locale::texts;
use crate::overlays::dialog;
use crate::style::{self, Palette};
use crate::widgets::button::Variant;

/// The name field, for the focus task.
pub(crate) const LIST_NAME_ID: widget::Id = widget::Id::new("list-name");

/// The dialog for `form` on its backdrop. It checks nothing: an empty name is
/// for the app to refuse.
pub(crate) fn view<'a>(palette: Palette, form: &'a ListForm) -> Element<'a, Message> {
    let catalog = texts();
    let actions = &catalog.actions;
    let (title, submit_label) = match form.mode {
        ListFormMode::Create => (&catalog.list_name.create_title, &actions.create),
        ListFormMode::Rename(_) => (&catalog.list_name.rename_title, &actions.rename),
    };

    // `text_input` has no height, so the padding makes up the row height.
    let line = style::FONT_SIZE_BODY * style::LINE_HEIGHT;
    let padding_y = (style::ROW_HEIGHT - line) / 2.0;

    let field = text_input(&catalog.list_name.placeholder, &form.name)
        .id(LIST_NAME_ID)
        .size(style::FONT_SIZE_BODY)
        .line_height(text::LineHeight::Relative(style::LINE_HEIGHT))
        .padding([padding_y, style::ROW_PADDING_X + style::BORDER_WIDTH])
        .style(move |_theme, status| style::text_field::standard(palette, status))
        .on_input(Message::ListNameChanged)
        .on_submit(Message::ListFormSubmitted);

    let frame = dialog::view(
        palette,
        title,
        field.into(),
        [
            (
                actions.cancel.as_str(),
                Variant::Secondary,
                Message::ListFormCancelled,
            ),
            (
                submit_label.as_str(),
                Variant::Primary,
                Message::ListFormSubmitted,
            ),
        ],
    );

    dialog::layer(palette, frame)
}
