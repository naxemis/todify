// Copyright (c) 2026 naxemis
// AGPL 3.0

// Full Release:
// Branch: chore/release-1.0.0 (last, before rc/1.0.0/rc-1)
// todo(core, gui): Set the version to 1.0.0 in core/Cargo.toml and gui/Cargo.toml.

use crate::app::App;

mod app;
mod locale;
mod overlays;
mod preferences;
mod screens;
mod style;
pub mod widgets;

fn main() -> iced::Result {
    iced::application(App::new, App::update, App::view)
        .title(App::title)
        .subscription(App::subscription)
        // Fonts from mockups/public/fonts, the mockups' --font-family.
        // Both weights are registered because Iced falls back silently.
        .font(include_bytes!("../assets/fonts/Inter-Regular.ttf"))
        .font(include_bytes!("../assets/fonts/Inter-SemiBold.ttf"))
        .default_font(style::FONT_NORMAL)
        .window_size((style::FRAME_WIDTH, style::FRAME_HEIGHT))
        // Iced would close the window before the app hears about it; every
        // close is now up to `App`, which first asks about unsaved changes.
        .exit_on_close_request(false)
        .run()
}
