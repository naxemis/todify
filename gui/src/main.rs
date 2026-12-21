// Copyright (c) 2026 naxemis
// AGPL 3.0

// MVP fixes:
// Branch: fix/core-corrupt-lists
// todo(core/local_storage/load): Before a recovery replaces a corrupt lists.json, keep the corrupt file as a timestamped copy.
// todo(core/local_storage/load): If that copy fails, return the error and leave lists.json unchanged.
// todo(core/local_storage/tests): Test that a recovery keeps the corrupt file, and makes no copy when lists.json is missing.
// todo(core/storage_error): Add the file path to the Deserialization error.
// todo(app/errors): Show that path in the detail of the load error.

// Branch: fix/gui-settings-button
// todo(widgets/sidebar): Hide the settings button until the Settings screen has content.

// Full Release:
// Sections and branches will be planned after the MVP is done.
// todo(screens/welcome): Add the welcome screen state, messages and view.
// todo(screens/settings): Add the settings screen state, messages and view.
// todo(app/mode): Add a working mode (normal or read-only); every save path checks it before writing.
// todo(app/save): Save 5 seconds after the last change.
// todo(core/storage_error/lock): Add a variant for a lock held by another instance, separate from I/O errors.
// todo(core/local_storage/lock): Hold an exclusive lock on todify.lock for the lifetime of LocalStorage (not on lists.json, which save replaces by rename).
// todo(core/local_storage/tests): Add startup snapshot and lock tests.
// todo(overlays/error): Add read-only and work-anyway buttons to the load error variant.
// todo(app/load): On a load error, switch the mode for read-only or work-anyway.
// todo(core/local_storage/save): Before the first save after a corrupt lists.json, keep the corrupt file as a timestamped copy.
// todo(overlays/toast): Show warnings as a toast that dismisses itself.
// todo(core/local_storage/sync): Report a failed application directory sync as a warning instead of ignoring it.
// todo(app/errors): Localize error messages once a second language or repeated wording appears.
// todo(app/errors): Keep a gui/locales/*.json catalog embedded with include_str!, and map StorageError to a key in one function.
// todo(app/errors): Core holds no user-facing text; error variants keep data, not formatted strings.

use crate::app::App;

mod app;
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
