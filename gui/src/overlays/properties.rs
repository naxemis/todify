// Copyright (c) 2026 naxemis
// AGPL 3.0

//! The dialog with the properties of one list, from
//! `mockups/src/overlays/PropertiesDialog.vue`.

use iced::widget::{column, row, text};
use iced::{Element, Length, alignment};
use todify_core::models::list::List;
use todify_core::models::property::Property;

use crate::app::Message;
use crate::locale::texts;
use crate::overlays::dialog;
use crate::style::{self, Palette};
use crate::widgets::button::{self, Variant};
use crate::widgets::property::kind_label;

/// The dialog for the properties of `list` on its backdrop: one row per
/// property in the order of adding, then "Add property".
pub(crate) fn view<'a>(palette: Palette, list: &'a List) -> Element<'a, Message> {
    let catalog = texts();
    let properties = list.get_all_properties();
    let mut rows = column![].spacing(style::DIALOG_GAP);

    if properties.is_empty() {
        let hint = text(&catalog.properties.empty)
            .size(style::FONT_SIZE_CAPTION)
            .style(move |_theme| style::text::secondary(palette));

        rows = rows.push(hint);
    }

    rows = rows.extend(
        properties
            .into_iter()
            .map(|property| property_row(palette, property)),
    );
    rows = rows.push(button::view(
        palette,
        Variant::Secondary,
        &catalog.properties.add_property,
        true,
        Message::CreatePropertyRequested,
    ));

    let frame = dialog::view(
        palette,
        &catalog.properties.title,
        rows.into(),
        [(
            catalog.actions.close.as_str(),
            Variant::Secondary,
            Message::PropertiesClosed,
        )],
    );

    dialog::layer(palette, frame)
}

/// The name, the type, "Edit" and "×". A long name wraps; the rest keeps its
/// width.
fn property_row<'a>(palette: Palette, property: &'a Property) -> Element<'a, Message> {
    let id = property.get_id();

    // `WordOrGlyph`: a long word breaks between glyphs, so it stays in the box.
    let name = text(property.get_name())
        .size(style::FONT_SIZE_BODY)
        .wrapping(text::Wrapping::WordOrGlyph)
        .width(Length::Fill);

    let kind = text(kind_label(property.get_kind()))
        .size(style::FONT_SIZE_CAPTION)
        .style(move |_theme| style::text::secondary(palette));

    row![
        name,
        kind,
        button::view(
            palette,
            Variant::Secondary,
            &texts().actions.edit,
            false,
            Message::EditPropertyRequested(id)
        ),
        button::view(
            palette,
            Variant::Secondary,
            "×",
            false,
            Message::DeletePropertyRequested(id)
        ),
    ]
    .spacing(style::BUTTON_GAP)
    .align_y(alignment::Vertical::Center)
    .into()
}
