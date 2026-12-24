// Copyright (c) 2026 naxemis
// AGPL 3.0

//! The dialog that chooses how the cards of a list are sorted, from
//! `mockups/src/overlays/SortDialog.vue`.

use iced::widget::{column, text};
use iced::{Element, Length};
use todify_core::models::property::Property;

use crate::app::{Message, SortForm};
use crate::locale::texts;
use crate::overlays::dialog;
use crate::style::{self, Palette};
use crate::widgets::button::Variant;
use crate::widgets::dropdown;
use crate::widgets::property::{DirectionOption, SortPropertyEntry};

/// The dialog for `form` on its backdrop, with the `properties` of its list in
/// their order. "None" has no direction, so its field is not shown then.
pub(crate) fn view<'a>(
    palette: Palette,
    form: &SortForm,
    properties: Vec<&'a Property>,
) -> Element<'a, Message> {
    let entries = SortPropertyEntry::all(&properties);
    // The field shows the label of the selected entry, so it is the entry with
    // the chosen ID and not one built from the ID alone.
    let selected = entries
        .iter()
        .find(|entry| entry.property_id == form.property_id)
        .cloned();

    let property = dropdown::view(
        palette,
        entries,
        selected,
        |entry: SortPropertyEntry<'a>| Message::SortPropertySelected(entry.property_id),
        Length::Fill,
    );

    let catalog = texts();
    let actions = &catalog.actions;
    let mut fields = column![labeled(
        palette,
        &catalog.sort_form.property_label,
        property
    )]
    .spacing(style::DIALOG_GAP);

    if form.property_id.is_some() {
        let direction = dropdown::view(
            palette,
            DirectionOption::ALL,
            Some(DirectionOption(form.direction)),
            |option| Message::SortDirectionSelected(option.0),
            Length::Fill,
        );

        fields = fields.push(labeled(
            palette,
            &catalog.sort_form.direction_label,
            direction,
        ));
    }

    let frame = dialog::view(
        palette,
        &catalog.sort_form.title,
        fields.into(),
        [
            (
                actions.cancel.as_str(),
                Variant::Secondary,
                Message::SortFormCancelled,
            ),
            (
                actions.apply.as_str(),
                Variant::Primary,
                Message::SortFormSubmitted,
            ),
        ],
    );

    dialog::layer(palette, frame)
}

/// A `field` under its `label`.
fn labeled<'a>(
    palette: Palette,
    label: &'a str,
    field: Element<'a, Message>,
) -> Element<'a, Message> {
    let label = text(label)
        .size(style::FONT_SIZE_CAPTION)
        .font(style::FONT_SEMIBOLD)
        .style(move |_theme| style::text::secondary(palette));

    column![label, field].spacing(style::FIELD_LABEL_GAP).into()
}
