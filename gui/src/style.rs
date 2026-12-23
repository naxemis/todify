// Copyright (c) 2026 naxemis
// AGPL 3.0

//! Sizes, typography and colors of the GUI.
//!
//! This is the Rust counterpart of `mockups/src/tokens.css`, and the names follow
//! the mapping in its header. Never change a value here without changing the
//! token, and the other way around.
//!
//! # Style functions
//!
//! The submodules turn a [`Palette`] into the style of one kind of widget:
//!
//! - a style function takes our own [`Palette`] explicitly (by value, it is
//!   `Copy`) and the status of the widget, and returns the `Style` of that
//!   widget in Iced;
//! - a widget calls it in a closure and ignores the `&Theme` of Iced:
//!   `.style(move |_theme, status| style::button::primary(palette, status))`;
//! - we do not use `iced::Theme::custom`: its palette has only a few colors and
//!   would lose our fields.
//!
//! The mockups define only rest and hover, so a pressed widget looks like a
//! hovered one, and a disabled widget looks like an active one.

pub mod button;
pub mod container;
pub mod context_menu;
pub mod dropdown;
pub mod scrollable;
pub mod sidebar;
pub mod text;
pub mod text_editor;
pub mod text_field;

use iced::{Color, Font, Shadow, Vector, color, font::Weight};
use serde::{Deserialize, Serialize};

// Spacing and sizes (theme-independent)

/// Content inset from the window edge.
pub const WINDOW_PADDING: f32 = 16.0;
pub const SIDEBAR_WIDTH: f32 = 180.0;
/// Inside the sidebar.
pub const SIDEBAR_PADDING: f32 = 8.0;
/// Between lists in the sidebar.
pub const SIDEBAR_ITEM_GAP: f32 = 4.0;
/// Between a screen header and its content.
pub const SCREEN_HEADER_GAP: f32 = 16.0;
/// Between the items of a screen header row.
pub const SCREEN_HEADER_ITEM_GAP: f32 = 8.0;
/// Between the lines and the button of a screen's centered block, e.g. the Home hint.
pub const EMPTY_STATE_GAP: f32 = 12.0;
/// Between the sections of the Settings screen.
pub const SETTINGS_SECTION_GAP: f32 = 16.0;
/// Between a Settings section label and its content.
pub const SETTINGS_LABEL_GAP: f32 = 4.0;
/// Width of a kanban column.
pub const BOARD_COLUMN_WIDTH: f32 = 200.0;
/// Between kanban columns.
pub const BOARD_COLUMN_GAP: f32 = 12.0;
/// Inside a kanban column.
pub const BOARD_COLUMN_PADDING: f32 = 8.0;
/// Between the column header and cards, and between cards.
pub const CARD_GAP: f32 = 8.0;
pub const CARD_PADDING_X: f32 = 12.0;
pub const CARD_PADDING_Y: f32 = 8.0;
/// Between the card name and description.
pub const CARD_TEXT_GAP: f32 = 4.0;
/// Sidebar and table rows.
pub const ROW_PADDING_X: f32 = 12.0;
/// Content is centered vertically, so there is no vertical padding.
pub const ROW_HEIGHT: f32 = 32.0;
pub const BUTTON_PADDING_X: f32 = 12.0;
/// The only off-scale spacing, see "Scale" in `tokens.css`.
pub const BUTTON_PADDING_Y: f32 = 6.0;
/// Between buttons in a row.
pub const BUTTON_GAP: f32 = 8.0;
/// Width of the dropdown field and its menu.
pub const DROPDOWN_WIDTH: f32 = 200.0;
/// Between the dropdown value and its arrow.
// Not `expect`: the token test uses it, so in the tests it is not dead.
#[allow(dead_code, reason = "`pick_list` of Iced has no setting for this gap")]
pub const DROPDOWN_HANDLE_GAP: f32 = 8.0;
/// Side of the checkbox square.
#[allow(dead_code, reason = "the checkbox of the card form is not built yet")]
pub const CHECKBOX_SIZE: f32 = 16.0;
/// Between the checkbox square and its label.
#[allow(dead_code, reason = "the checkbox of the card form is not built yet")]
pub const CHECKBOX_GAP: f32 = 8.0;
/// Width of the context menu.
pub const CONTEXT_MENU_WIDTH: f32 = 160.0;
/// Inside the context menu.
pub const CONTEXT_MENU_PADDING: f32 = 4.0;
pub const DIALOG_WIDTH: f32 = 360.0;
/// Inside the dialog.
pub const DIALOG_PADDING: f32 = 16.0;
/// Between title, body and button row, and between the fields in the body.
pub const DIALOG_GAP: f32 = 12.0;
/// Taller dialog content scrolls; the title and the buttons stay.
pub const DIALOG_BODY_MAX_HEIGHT: f32 = 320.0;
/// Between a field and its label above or its error message below.
pub const FIELD_LABEL_GAP: f32 = 4.0;
/// Between the "More details" switch and the detail, in the error dialog and the toast.
pub const DETAILS_GAP: f32 = 4.0;
/// Multi-line text field, e.g. the card description; fixed, the text scrolls inside.
pub const TEXT_AREA_HEIGHT: f32 = 120.0;
/// Inside a multi-line text field; a single-line field centers its text instead.
pub const TEXT_AREA_PADDING_Y: f32 = 8.0;
/// The toast grows with its content up to this width, then the text wraps.
pub const TOAST_MAX_WIDTH: f32 = 320.0;
pub const TOAST_PADDING: f32 = 12.0;
/// Distance from the window edge.
pub const TOAST_OFFSET: f32 = 16.0;
/// Between the title row and the message.
pub const TOAST_GAP: f32 = 4.0;
/// Between the title and the "×" button.
pub const TOAST_CLOSE_GAP: f32 = 8.0;
/// Between the content of the toast and its details section.
pub const TOAST_DETAILS_GAP: f32 = 8.0;
/// Must match `window_size` in `gui/src/main.rs`.
pub const FRAME_WIDTH: f32 = 640.0;
pub const FRAME_HEIGHT: f32 = 480.0;

// Corner radius (theme-independent)
// Radii grow with element size; a nested element's radius is smaller than its parent's.

pub const BUTTON_RADIUS: f32 = 6.0;
/// Dropdown field and menu.
pub const DROPDOWN_RADIUS: f32 = 6.0;
/// Text field, e.g. the list name.
pub const TEXT_FIELD_RADIUS: f32 = 6.0;
#[allow(dead_code, reason = "the checkbox of the card form is not built yet")]
pub const CHECKBOX_RADIUS: f32 = 4.0;
pub const CONTEXT_MENU_RADIUS: f32 = 6.0;
/// Sidebar and table rows.
pub const ROW_RADIUS: f32 = 4.0;
pub const BOARD_COLUMN_RADIUS: f32 = 8.0;
pub const CARD_RADIUS: f32 = 6.0;
pub const DIALOG_RADIUS: f32 = 10.0;
pub const TOAST_RADIUS: f32 = 10.0;

// Border and shadow (theme-independent)
// The shadow is split into numbers because Iced describes it with color, offset
// and blur_radius fields, not one box-shadow string. There is no horizontal
// offset (always 0); the shadow color is added with the color palette.

pub const BORDER_WIDTH: f32 = 1.0;
/// Dialog and toast.
pub const OVERLAY_SHADOW_OFFSET_Y: f32 = 4.0;
pub const OVERLAY_SHADOW_BLUR: f32 = 16.0;

// Typography (theme-independent)
// A single font family with no fallback. Iced falls back silently when a font is
// not loaded, so check in the GUI that both font files are registered.

pub const FONT_FAMILY: &str = "Inter";
/// CSS value: 400.
pub const FONT_WEIGHT_NORMAL: Weight = Weight::Normal;
/// CSS value: 600.
pub const FONT_WEIGHT_SEMIBOLD: Weight = Weight::Semibold;
/// Matches Iced's default relative line height.
pub const LINE_HEIGHT: f32 = 1.3;
/// Captions, empty states.
pub const FONT_SIZE_CAPTION: f32 = 12.0;
/// All regular text.
pub const FONT_SIZE_BODY: f32 = 14.0;
pub const FONT_SIZE_DIALOG_TITLE: f32 = 16.0;
pub const FONT_SIZE_SCREEN_TITLE: f32 = 20.0;

// Fonts

/// Not a token: a convenience built from the typography tokens above.
pub const FONT_NORMAL: Font = Font {
    weight: FONT_WEIGHT_NORMAL,
    ..Font::with_name(FONT_FAMILY)
};
/// Not a token: a convenience built from the typography tokens above.
pub const FONT_SEMIBOLD: Font = Font {
    weight: FONT_WEIGHT_SEMIBOLD,
    ..Font::with_name(FONT_FAMILY)
};

// Colors

/// The colors of one theme, one field per `--color-*` token.
///
/// A new theme adds a constant of this type and never renames a field.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Palette {
    pub window: Color,
    /// Dialog, toast, table.
    pub panel: Color,
    /// Card tile on a board column.
    pub card: Color,
    pub sidebar: Color,
    pub row_hover: Color,
    /// Selected list.
    pub row_selected: Color,
    /// Element boundaries (Dropdown field and menu, dialog, toast); contrast at
    /// least 3.0 on panel and window.
    pub border: Color,
    /// Sidebar separators; decorative, no minimum contrast.
    pub separator: Color,
    pub text: Color,
    /// Captions, empty states.
    pub text_secondary: Color,
    /// The primary button is filled but muted, in the tone of the theme; only
    /// High Contrast makes it stand out. Its text must keep a contrast of at
    /// least 4.5 on both the base and the hover color.
    pub primary_button: Color,
    pub primary_button_hover: Color,
    pub primary_button_text: Color,
    /// The secondary button (e.g. Cancel) never has a background; hover only
    /// changes the text color.
    pub secondary_button_text: Color,
    pub secondary_button_text_hover: Color,
    /// Delete.
    pub danger_button: Color,
    pub danger_button_hover: Color,
    pub danger_button_text: Color,
    /// Warning title in the toast.
    pub toast_title: Color,
    /// Read-only mode indicator in a screen header.
    pub read_only: Color,
    /// Dims the screen under a dialog.
    pub backdrop: Color,
    /// Dialog and toast shadow.
    pub shadow: Color,
    // The dragged item reads as inactive, so its text is deliberately below the
    // contrast minimums of normal text.
    /// Background of the dragged column.
    pub drag_source_column: Color,
    /// Background of a dragged card, and of the cards in a dragged column.
    pub drag_source_card: Color,
    /// All text of the dragged item.
    pub drag_source_text: Color,
}

/// The default theme, Dark Blue: `:root` in `tokens.css`.
pub const DARK_BLUE: Palette = Palette {
    window: color!(0x121829),
    panel: color!(0x1c2440),
    card: color!(0x252e4d),
    sidebar: color!(0x0e1322),
    row_hover: color!(0x1a2135),
    row_selected: color!(0x28324f),
    border: color!(0x6a7499),
    separator: color!(0x262f4a),
    text: color!(0xfafaff),
    text_secondary: color!(0x9aa2c2),
    primary_button: color!(0x283152),
    primary_button_hover: color!(0x303a5e),
    primary_button_text: color!(0xfafaff),
    secondary_button_text: color!(0xb2b8d1),
    secondary_button_text_hover: color!(0xfafaff),
    danger_button: color!(0x3a2440),
    danger_button_hover: color!(0x462b4d),
    danger_button_text: color!(0xf08fa0),
    toast_title: color!(0xe8cf96),
    read_only: color!(0xe8cf96),
    backdrop: color!(0, 0, 0, 0.5),
    shadow: color!(0, 0, 0, 0.4),
    drag_source_column: color!(0x171e34),
    drag_source_card: color!(0x1f2744),
    drag_source_text: color!(0x6a7499),
};

/// The Light theme: `[data-theme="light"]` in `tokens.css`.
///
/// Surfaces: cards are the lightest, board columns are darker than the window.
/// The primary button darkens on hover instead of lightening.
pub const LIGHT: Palette = Palette {
    window: color!(0xf6f7fb),
    panel: color!(0xe6e9f1), // darker than the window, not lighter
    card: color!(0xffffff),
    sidebar: color!(0xeceef4),
    row_hover: color!(0xe0e4ee), // rows darken on hover and selection
    row_selected: color!(0xcfd5e8),
    border: color!(0x737c99),
    separator: color!(0xd6dbe6),
    text: color!(0x1b1f2e),
    text_secondary: color!(0x5b6275),
    primary_button: color!(0xd3d9ec),
    primary_button_hover: color!(0xc5cde6), // darkens
    primary_button_text: color!(0x1b1f2e),
    secondary_button_text: color!(0x4a5168),
    secondary_button_text_hover: color!(0x1b1f2e),
    danger_button: color!(0xfde8ec),
    danger_button_hover: color!(0xfbd5dd), // darkens
    danger_button_text: color!(0xb4233c),
    toast_title: color!(0x8a5a00),
    read_only: color!(0x8a5a00),
    backdrop: color!(15, 20, 35, 0.35),
    shadow: color!(15, 20, 35, 0.16),
    drag_source_column: color!(0xeef0f6),
    drag_source_card: color!(0xf3f4f8),
    drag_source_text: color!(0x737c99),
};

/// The Graphite theme: `[data-theme="graphite"]` in `tokens.css`.
///
/// Dark and neutral. Surface lightness matches Dark Blue; the warnings are the
/// same as in Dark Blue.
pub const GRAPHITE: Palette = Palette {
    window: color!(0x1a1a1d),
    panel: color!(0x232327),
    card: color!(0x2c2c31),
    sidebar: color!(0x141416),
    row_hover: color!(0x202024),
    row_selected: color!(0x303036),
    border: color!(0x76767e),
    separator: color!(0x2c2c31),
    text: color!(0xf4f4f5),
    text_secondary: color!(0xa1a1aa),
    primary_button: color!(0x34343a),
    primary_button_hover: color!(0x3d3d44),
    primary_button_text: color!(0xfafaff),
    secondary_button_text: color!(0xb4b4bc),
    secondary_button_text_hover: color!(0xf4f4f5),
    danger_button: color!(0x3b2226), // neutral dark red, not purplish
    danger_button_hover: color!(0x482a2f),
    danger_button_text: color!(0xf2909c),
    toast_title: color!(0xe8cf96),
    read_only: color!(0xe8cf96),
    backdrop: color!(0, 0, 0, 0.55), // stronger: the window is closer to black
    shadow: color!(0, 0, 0, 0.45),   // stronger, like the backdrop
    drag_source_column: color!(0x1f1f22),
    drag_source_card: color!(0x27272b),
    drag_source_text: color!(0x76767e),
};

/// The High Contrast theme: `[data-theme="high-contrast"]` in `tokens.css`.
///
/// Minimum contrast ratios are 7.0 for text and 4.5 for borders. Hover and
/// selection differ in lightness. The primary button is inverted (white with
/// black text), so it stands out without an accent color.
pub const HIGH_CONTRAST: Palette = Palette {
    window: color!(0x0d0d0d),
    panel: color!(0x1c1c1c),
    card: color!(0x2e2e2e),
    sidebar: color!(0x000000),
    row_hover: color!(0x262626),
    row_selected: color!(0x404040),
    border: color!(0xa0a0a0),
    separator: color!(0x5a5a5a),
    text: color!(0xffffff),
    text_secondary: color!(0xc4c4c4),
    primary_button: color!(0xffffff),
    primary_button_hover: color!(0xd9d9d9), // darkens
    primary_button_text: color!(0x000000),
    secondary_button_text: color!(0xd8d8d8),
    secondary_button_text_hover: color!(0xffffff),
    danger_button: color!(0x4a0f1a),
    danger_button_hover: color!(0x5c1422),
    danger_button_text: color!(0xffb3bf),
    toast_title: color!(0xffd166),
    read_only: color!(0xffd166),
    backdrop: color!(0, 0, 0, 0.7),
    shadow: color!(0, 0, 0, 0.6),
    drag_source_column: color!(0x151515),
    drag_source_card: color!(0x252525),
    drag_source_text: color!(0xa0a0a0),
};

// Themes

/// The themes offered in the Settings screen.
///
/// The display order and the labels follow `mockups/src/fixtures/themes.js`, and
/// so do the IDs under which a theme is saved.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ThemeId {
    /// The default theme.
    #[default]
    DarkBlue,
    /// The only light theme.
    Light,
    /// Dark and neutral.
    Graphite,
    /// The theme with the strongest contrast.
    HighContrast,
}

impl ThemeId {
    /// Every theme, in display order.
    pub const ALL: [ThemeId; 4] = [
        ThemeId::DarkBlue,
        ThemeId::Light,
        ThemeId::Graphite,
        ThemeId::HighContrast,
    ];

    /// The colors of this theme.
    pub fn palette(self) -> Palette {
        // No `_` arm: a new variant must not compile until it has a palette.
        match self {
            ThemeId::DarkBlue => DARK_BLUE,
            ThemeId::Light => LIGHT,
            ThemeId::Graphite => GRAPHITE,
            ThemeId::HighContrast => HIGH_CONTRAST,
        }
    }

    /// The name of this theme shown to the user.
    pub fn label(self) -> &'static str {
        match self {
            ThemeId::DarkBlue => "Dark Blue",
            ThemeId::Light => "Light",
            ThemeId::Graphite => "Graphite",
            ThemeId::HighContrast => "High Contrast",
        }
    }
}

/// Writes [`ThemeId::label`]. `pick_list` takes the option text from
/// `ToString`, which `Display` provides.
impl std::fmt::Display for ThemeId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.label())
    }
}

// Shared by the submodules

/// The shadow of an overlay. It falls straight down.
///
/// Used by `container::dialog`, `container::toast` and `dropdown::menu`.
pub(crate) fn overlay_shadow(palette: Palette) -> Shadow {
    Shadow {
        color: palette.shadow,
        offset: Vector::new(0.0, OVERLAY_SHADOW_OFFSET_Y),
        blur_radius: OVERLAY_SHADOW_BLUR,
    }
}

/// Checks that this module and `mockups/src/tokens.css` hold the same values.
#[cfg(test)]
mod tests {
    use std::collections::{BTreeMap, BTreeSet};
    use std::fmt::Debug;

    use super::*;

    const CSS: &str = include_str!("../../mockups/src/tokens.css");
    const COLOR_PREFIX: &str = "--color-";
    const GALLERY_PREFIX: &str = "--gallery-";

    /// One `selector { ... }` block, borrowing from the comment-free CSS.
    struct Block<'a> {
        selector: &'a str,
        /// `(token name, raw value)`, in file order.
        declarations: Vec<(&'a str, &'a str)>,
    }

    /// The value of a token that is not a color.
    #[derive(Debug, Clone, Copy, PartialEq)]
    enum Value<'a> {
        Number(f32),
        Text(&'a str),
        Weight(Weight),
    }

    /// Replaces every `/* ... */` comment with a space.
    fn strip_comments(css: &str) -> String {
        let mut stripped = String::new();
        let mut rest = css;
        while let Some((before, comment)) = rest.split_once("/*") {
            stripped.push_str(before);
            stripped.push(' ');
            let (_, after) = comment.split_once("*/").expect("unterminated comment");
            rest = after;
        }
        stripped.push_str(rest);
        stripped
    }

    /// Returns the `:root` and theme blocks. Expects CSS without comments and
    /// without nested blocks.
    fn parse_blocks(css: &str) -> Vec<Block<'_>> {
        css.split('}')
            .filter_map(|chunk| chunk.split_once('{'))
            .map(|(selector, body)| (selector.trim(), body))
            .filter(|(selector, _)| *selector == ":root" || selector.starts_with("[data-theme="))
            .map(|(selector, body)| Block {
                selector,
                declarations: body
                    .split(';')
                    .filter_map(|declaration| declaration.split_once(':'))
                    .map(|(name, value)| (name.trim(), value.trim()))
                    .filter(|(name, _)| name.starts_with("--"))
                    .filter(|(name, _)| !name.starts_with(GALLERY_PREFIX))
                    .collect(),
            })
            .collect()
    }

    /// The declarations of one selector. As in CSS, a later one wins.
    fn declarations<'a>(blocks: &[Block<'a>], selector: &str) -> BTreeMap<&'a str, &'a str> {
        blocks
            .iter()
            .filter(|block| block.selector == selector)
            .flat_map(|block| block.declarations.iter().copied())
            .collect()
    }

    /// Reads `raw` as the same kind of value as `expected`.
    fn parse_value<'a>(raw: &'a str, expected: &Value<'_>) -> Option<Value<'a>> {
        match expected {
            Value::Number(_) => raw
                .strip_suffix("px")
                .unwrap_or(raw)
                .parse()
                .ok()
                .map(Value::Number),
            Value::Text(_) => raw.strip_prefix('"')?.strip_suffix('"').map(Value::Text),
            Value::Weight(_) => match raw {
                "400" => Some(Value::Weight(Weight::Normal)),
                "600" => Some(Value::Weight(Weight::Semibold)),
                _ => None,
            },
        }
    }

    /// Reads `#rrggbb` or `rgba(r, g, b, a)`.
    fn parse_color(raw: &str) -> Option<Color> {
        if let Some(hex) = raw.strip_prefix('#') {
            if hex.len() != 6 {
                return None;
            }
            let channel = |start: usize| -> Option<u8> {
                u8::from_str_radix(hex.get(start..start + 2)?, 16).ok()
            };
            return Some(Color::from_rgb8(channel(0)?, channel(2)?, channel(4)?));
        }

        let list = raw.strip_prefix("rgba(")?.strip_suffix(')')?;
        let parts: Vec<&str> = list.split(',').map(str::trim).collect();
        let [r, g, b, a] = parts[..] else {
            return None;
        };
        Some(Color::from_rgba8(
            r.parse().ok()?,
            g.parse().ok()?,
            b.parse().ok()?,
            a.parse().ok()?,
        ))
    }

    /// Adds an error for every token that is on one side only or differs.
    fn compare<'a, T: PartialEq + Debug>(
        selector: &str,
        css: &BTreeMap<&str, &'a str>,
        rust: &BTreeMap<&str, T>,
        parse: impl Fn(&'a str, &T) -> Option<T>,
        errors: &mut Vec<String>,
    ) {
        for (name, raw) in css {
            match rust.get(name) {
                None => errors.push(format!("{selector} {name}: css {raw}, missing in rust")),
                Some(expected) if parse(raw, expected).as_ref() != Some(expected) => {
                    errors.push(format!("{selector} {name}: css {raw}, rust {expected:?}"));
                }
                Some(_) => {}
            }
        }
        for name in rust.keys().filter(|name| !css.contains_key(*name)) {
            errors.push(format!("{selector} {name}: missing in css"));
        }
    }

    fn selector(theme: ThemeId) -> &'static str {
        // No `_` arm: a new variant must not compile until it has a selector.
        match theme {
            ThemeId::DarkBlue => ":root",
            ThemeId::Light => r#"[data-theme="light"]"#,
            ThemeId::Graphite => r#"[data-theme="graphite"]"#,
            ThemeId::HighContrast => r#"[data-theme="high-contrast"]"#,
        }
    }

    fn color_tokens(palette: Palette) -> BTreeMap<&'static str, Color> {
        // No `..`: a new field must not compile until it is listed here.
        let Palette {
            window,
            panel,
            card,
            sidebar,
            row_hover,
            row_selected,
            border,
            separator,
            text,
            text_secondary,
            primary_button,
            primary_button_hover,
            primary_button_text,
            secondary_button_text,
            secondary_button_text_hover,
            danger_button,
            danger_button_hover,
            danger_button_text,
            toast_title,
            read_only,
            backdrop,
            shadow,
            drag_source_column,
            drag_source_card,
            drag_source_text,
        } = palette;

        BTreeMap::from([
            ("--color-window", window),
            ("--color-panel", panel),
            ("--color-card", card),
            ("--color-sidebar", sidebar),
            ("--color-row-hover", row_hover),
            ("--color-row-selected", row_selected),
            ("--color-border", border),
            ("--color-separator", separator),
            ("--color-text", text),
            ("--color-text-secondary", text_secondary),
            ("--color-primary-button", primary_button),
            ("--color-primary-button-hover", primary_button_hover),
            ("--color-primary-button-text", primary_button_text),
            ("--color-secondary-button-text", secondary_button_text),
            (
                "--color-secondary-button-text-hover",
                secondary_button_text_hover,
            ),
            ("--color-danger-button", danger_button),
            ("--color-danger-button-hover", danger_button_hover),
            ("--color-danger-button-text", danger_button_text),
            ("--color-toast-title", toast_title),
            ("--color-read-only", read_only),
            ("--color-backdrop", backdrop),
            ("--color-shadow", shadow),
            ("--color-drag-source-column", drag_source_column),
            ("--color-drag-source-card", drag_source_card),
            ("--color-drag-source-text", drag_source_text),
        ])
    }

    #[test]
    fn non_color_tokens_match_css() {
        use Value::{Number, Text};

        let table = BTreeMap::from([
            ("--window-padding", Number(WINDOW_PADDING)),
            ("--sidebar-width", Number(SIDEBAR_WIDTH)),
            ("--sidebar-padding", Number(SIDEBAR_PADDING)),
            ("--sidebar-item-gap", Number(SIDEBAR_ITEM_GAP)),
            ("--screen-header-gap", Number(SCREEN_HEADER_GAP)),
            ("--screen-header-item-gap", Number(SCREEN_HEADER_ITEM_GAP)),
            ("--empty-state-gap", Number(EMPTY_STATE_GAP)),
            ("--settings-section-gap", Number(SETTINGS_SECTION_GAP)),
            ("--settings-label-gap", Number(SETTINGS_LABEL_GAP)),
            ("--board-column-width", Number(BOARD_COLUMN_WIDTH)),
            ("--board-column-gap", Number(BOARD_COLUMN_GAP)),
            ("--board-column-padding", Number(BOARD_COLUMN_PADDING)),
            ("--card-gap", Number(CARD_GAP)),
            ("--card-padding-x", Number(CARD_PADDING_X)),
            ("--card-padding-y", Number(CARD_PADDING_Y)),
            ("--card-text-gap", Number(CARD_TEXT_GAP)),
            ("--row-padding-x", Number(ROW_PADDING_X)),
            ("--row-height", Number(ROW_HEIGHT)),
            ("--button-padding-x", Number(BUTTON_PADDING_X)),
            ("--button-padding-y", Number(BUTTON_PADDING_Y)),
            ("--button-gap", Number(BUTTON_GAP)),
            ("--dropdown-width", Number(DROPDOWN_WIDTH)),
            ("--dropdown-handle-gap", Number(DROPDOWN_HANDLE_GAP)),
            ("--checkbox-size", Number(CHECKBOX_SIZE)),
            ("--checkbox-gap", Number(CHECKBOX_GAP)),
            ("--context-menu-width", Number(CONTEXT_MENU_WIDTH)),
            ("--context-menu-padding", Number(CONTEXT_MENU_PADDING)),
            ("--dialog-width", Number(DIALOG_WIDTH)),
            ("--dialog-padding", Number(DIALOG_PADDING)),
            ("--dialog-gap", Number(DIALOG_GAP)),
            ("--dialog-body-max-height", Number(DIALOG_BODY_MAX_HEIGHT)),
            ("--field-label-gap", Number(FIELD_LABEL_GAP)),
            ("--details-gap", Number(DETAILS_GAP)),
            ("--text-area-height", Number(TEXT_AREA_HEIGHT)),
            ("--text-area-padding-y", Number(TEXT_AREA_PADDING_Y)),
            ("--toast-max-width", Number(TOAST_MAX_WIDTH)),
            ("--toast-padding", Number(TOAST_PADDING)),
            ("--toast-offset", Number(TOAST_OFFSET)),
            ("--toast-gap", Number(TOAST_GAP)),
            ("--toast-close-gap", Number(TOAST_CLOSE_GAP)),
            ("--toast-details-gap", Number(TOAST_DETAILS_GAP)),
            ("--frame-width", Number(FRAME_WIDTH)),
            ("--frame-height", Number(FRAME_HEIGHT)),
            ("--button-radius", Number(BUTTON_RADIUS)),
            ("--dropdown-radius", Number(DROPDOWN_RADIUS)),
            ("--text-field-radius", Number(TEXT_FIELD_RADIUS)),
            ("--checkbox-radius", Number(CHECKBOX_RADIUS)),
            ("--context-menu-radius", Number(CONTEXT_MENU_RADIUS)),
            ("--row-radius", Number(ROW_RADIUS)),
            ("--board-column-radius", Number(BOARD_COLUMN_RADIUS)),
            ("--card-radius", Number(CARD_RADIUS)),
            ("--dialog-radius", Number(DIALOG_RADIUS)),
            ("--toast-radius", Number(TOAST_RADIUS)),
            ("--border-width", Number(BORDER_WIDTH)),
            ("--overlay-shadow-offset-y", Number(OVERLAY_SHADOW_OFFSET_Y)),
            ("--overlay-shadow-blur", Number(OVERLAY_SHADOW_BLUR)),
            ("--font-family", Text(FONT_FAMILY)),
            ("--font-weight-normal", Value::Weight(FONT_WEIGHT_NORMAL)),
            (
                "--font-weight-semibold",
                Value::Weight(FONT_WEIGHT_SEMIBOLD),
            ),
            ("--line-height", Number(LINE_HEIGHT)),
            ("--font-size-caption", Number(FONT_SIZE_CAPTION)),
            ("--font-size-body", Number(FONT_SIZE_BODY)),
            ("--font-size-dialog-title", Number(FONT_SIZE_DIALOG_TITLE)),
            ("--font-size-screen-title", Number(FONT_SIZE_SCREEN_TITLE)),
        ]);

        let css = strip_comments(CSS);
        let mut in_css = declarations(&parse_blocks(&css), ":root");
        in_css.retain(|name, _| !name.starts_with(COLOR_PREFIX));

        let mut errors = Vec::new();
        compare(":root", &in_css, &table, parse_value, &mut errors);
        assert!(errors.is_empty(), "\n{}", errors.join("\n"));
    }

    #[test]
    fn theme_blocks_match_theme_ids() {
        let css = strip_comments(CSS);
        let in_css: BTreeSet<&str> = parse_blocks(&css)
            .iter()
            .map(|block| block.selector)
            .collect();
        let in_rust = BTreeSet::from(ThemeId::ALL.map(selector));

        let mut errors = Vec::new();
        for selector in in_css.difference(&in_rust) {
            errors.push(format!("{selector}: block in css, no ThemeId"));
        }
        for selector in in_rust.difference(&in_css) {
            errors.push(format!("{selector}: ThemeId, no block in css"));
        }
        assert!(errors.is_empty(), "\n{}", errors.join("\n"));
    }

    #[test]
    fn palettes_match_css() {
        let css = strip_comments(CSS);
        let blocks = parse_blocks(&css);

        let mut errors = Vec::new();
        for theme in ThemeId::ALL {
            let selector = selector(theme);
            let mut in_css = declarations(&blocks, selector);
            in_css.retain(|name, _| name.starts_with(COLOR_PREFIX));

            let in_rust = color_tokens(theme.palette());
            compare(
                selector,
                &in_css,
                &in_rust,
                |raw, _| parse_color(raw),
                &mut errors,
            );
        }
        assert!(errors.is_empty(), "\n{}", errors.join("\n"));
    }
}
