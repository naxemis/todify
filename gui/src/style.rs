// Copyright (c) 2026 naxemis
// AGPL 3.0

//! Sizes, typography and colors of the GUI.
//!
//! This is the Rust counterpart of `mockups/src/tokens.css`, and the names follow
//! the mapping in its header. Never change a value here without changing the
//! token, and the other way around.

// No widget uses this module yet. Remove this once widgets use it.
#![allow(dead_code)]

use iced::{Color, Font, color, font::Weight};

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
pub const DROPDOWN_HANDLE_GAP: f32 = 8.0;
pub const DIALOG_WIDTH: f32 = 360.0;
/// Inside the dialog.
pub const DIALOG_PADDING: f32 = 16.0;
/// Between title, body and button row.
pub const DIALOG_GAP: f32 = 12.0;
/// The toast grows with its content up to this width, then the text wraps.
pub const TOAST_MAX_WIDTH: f32 = 320.0;
pub const TOAST_PADDING: f32 = 12.0;
/// Distance from the window edge.
pub const TOAST_OFFSET: f32 = 16.0;
/// Between the title row and the message.
pub const TOAST_GAP: f32 = 4.0;
/// Between the title and the "×" button.
pub const TOAST_CLOSE_GAP: f32 = 8.0;
/// Must match `window_size` in `gui/src/main.rs`.
pub const FRAME_WIDTH: f32 = 640.0;
pub const FRAME_HEIGHT: f32 = 480.0;

// Corner radius (theme-independent)
// Radii grow with element size; a nested element's radius is smaller than its parent's.

pub const BUTTON_RADIUS: f32 = 6.0;
/// Dropdown field and menu.
pub const DROPDOWN_RADIUS: f32 = 6.0;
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
};

// Themes

/// The themes offered in the Settings screen.
///
/// The display order and the labels follow `mockups/src/fixtures/themes.js`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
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
