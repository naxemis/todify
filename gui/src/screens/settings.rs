// Copyright (c) 2026 naxemis
// AGPL 3.0

//! The Settings screen, from `mockups/src/screens/Settings.vue`: a header with
//! "← Back" and, under it, the sections "Theme", "Data file" and "About". It has
//! no sidebar and it scrolls when the window is too small.

use std::path::Path;

use iced::widget::{column, row, scrollable, text};
use iced::{Element, Length, alignment};

use crate::app::Message;
use crate::locale::{fill, texts};
use crate::style::{self, Palette, ThemeId};
use crate::widgets::button::{self, Variant};
use crate::widgets::dropdown;

/// The whole screen. Without `data_path`, when the data folder could not be
/// found, there is no "Data file" section.
pub(crate) fn view<'a>(
    palette: Palette,
    theme: ThemeId,
    data_path: Option<&Path>,
) -> Element<'a, Message> {
    let catalog = texts();

    let title = text(&catalog.settings.title)
        .size(style::FONT_SIZE_SCREEN_TITLE)
        .font(style::FONT_SEMIBOLD);

    let header = row![
        button::view(
            palette,
            Variant::Secondary,
            &catalog.settings.back,
            false,
            Message::SettingsClosed
        ),
        title,
    ]
    .spacing(style::BUTTON_GAP)
    .align_y(alignment::Vertical::Center);

    let theme_dropdown = dropdown::view(
        palette,
        ThemeId::ALL,
        Some(theme),
        Message::ThemeSelected,
        style::DROPDOWN_WIDTH,
    );
    let mut sections = column![section(palette, &catalog.settings.theme, theme_dropdown)]
        .spacing(style::SETTINGS_SECTION_GAP);

    if let Some(path) = data_path {
        // A path may have no spaces, so it also wraps between characters.
        let path = text(path.display().to_string())
            .size(style::FONT_SIZE_BODY)
            .wrapping(text::Wrapping::WordOrGlyph);

        sections = sections.push(section(palette, &catalog.settings.data_file, path));
    }

    let version = text(version_text())
        .size(style::FONT_SIZE_BODY)
        .style(move |_theme| style::text::secondary(palette));
    let sections = sections.push(section(palette, &catalog.settings.about, version));

    // No height of `Fill` inside: a `scrollable` gives its content as much
    // height as it asks for.
    let content = column![header, sections]
        .spacing(style::SCREEN_HEADER_GAP)
        .width(Length::Fill)
        .padding(style::WINDOW_PADDING);

    scrollable(content)
        .width(Length::Fill)
        .height(Length::Fill)
        .style(move |_theme, status| style::scrollable::standard(palette, status))
        .into()
}

/// One section: its label above its content.
fn section<'a>(
    palette: Palette,
    label: &'a str,
    content: impl Into<Element<'a, Message>>,
) -> Element<'a, Message> {
    let label = text(label)
        .size(style::FONT_SIZE_CAPTION)
        .font(style::FONT_SEMIBOLD)
        .style(move |_theme| style::text::secondary(palette));

    column![label, content.into()]
        .spacing(style::SETTINGS_LABEL_GAP)
        .into()
}

/// The name and the version of this build, for the "About" section.
fn version_text() -> String {
    fill(
        &texts().settings.version,
        &[("version", env!("CARGO_PKG_VERSION"))],
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_version_text_names_the_package_version() {
        assert_eq!(
            version_text(),
            concat!("Todify ", env!("CARGO_PKG_VERSION"))
        );
    }
}
