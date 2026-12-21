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
// Branch: feat/gui-toast
// todo(overlays/toast): Show warnings as a toast that dismisses itself.
// todo(app): Show one warning at a time; the next one appears after the current toast closes.
// todo(core/local_storage/sync): Report a failed application directory sync as a warning instead of ignoring it.

// Branch: feat/work-anyway
// todo(core/local_storage/save): Before "work anyway" overwrites a lists.json that failed to load, keep it as a timestamped copy.
// todo(overlays/error): Add a work-anyway button to the load error variant.
// todo(app/load): On work-anyway, start with empty lists.

// Branch: feat/single-instance-lock
// todo(core/storage_error/lock): Add a variant for a lock held by another instance, separate from I/O errors.
// todo(core/local_storage/lock): Hold an exclusive lock on todify.lock for the lifetime of LocalStorage (not on lists.json, which save replaces by rename).
// todo(core/local_storage/tests): Add lock tests.
// todo(overlays/error): Add a lock error variant with retry and quit buttons.

// Branch: feat/read-only-mode
// todo(core/local_storage): Open the storage without the lock for reading only; a recovery then writes nothing.
// todo(app/mode): Add a working mode (normal or read-only); every save path checks it before writing, also the startup snapshot.
// todo(app/mode): Block editing and dragging in read-only mode.
// todo(screens/list): Show the "Read-only" label next to the list name.
// todo(overlays/error): Add a read-only button to the lock error variant.

// Branch: feat/gui-autosave
// todo(app/save): Save 5 seconds after the last change.
// todo(app/save): After a failed autosave, wait for the next change instead of retrying in a loop.

// Branch: feat/gui-settings
// todo(screens/settings): Add the settings screen state, messages and view.
// todo(preferences): Save the chosen theme and load it at startup.
// todo(widgets/sidebar): Show the settings button again.

// Branch: feat/gui-welcome
// todo(screens/welcome): Add the welcome screen state, messages and view.

// Branch: feat/card-properties (mockups first)
// todo(core/models/card): Add card properties, and decide whether they need a new format version.

// Branch: feat/card-sorting (mockups first)
// todo(core): Sort cards by their properties.

// Branch: feat/import-export (mockups first)
// todo(core): Import and export lists to and from a file chosen by the user.

// Branch: feat/localized-errors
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
