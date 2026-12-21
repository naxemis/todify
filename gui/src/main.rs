// Copyright (c) 2026 naxemis
// AGPL 3.0

// MVP:
// Branch: feat/gui-confirm-dialog
// todo(overlays/confirm): Add a confirmation dialog with a message and confirm/cancel buttons.
// todo(app): Store the pending action in App; the dialog never knows what it controls.
// todo(overlays/context_menu): Add a "Delete" item to the list menu that asks for confirmation first.
// todo(app): Deleting the selected list clears the selection.

// Branch: feat/mockups-board-editing
// todo(mockups/widgets/table): Add an "Add column" button where the next column would be, also on an empty list.
// todo(mockups/widgets/table): Add an "Add card" button under the last card of each column, also in an empty column.
// todo(mockups/widgets/table): Emit a context menu request on a right click on a column name or a card.
// todo(mockups/overlays/column_name): Add the column name dialog for create and rename, like ListNameDialog.
// todo(mockups/overlays/card_form): Add the card dialog with name and description fields for create and edit.
// todo(mockups/widgets/table): Show a dragged column or card and the place where it will land.
// todo(mockups/gallery): Add scenes for the new buttons, menus, dialogs, delete confirmations and drag states.

// Branch: feat/gui-columns
// todo(app): Let the context menu target a list or a column; the menu never knows what it controls.
// todo(widgets/table): Add the "Add column" button after the last column, also on an empty list.
// todo(overlays/column_name): Add the column name dialog for create and rename.
// todo(app): Open the column context menu with "Rename" and "Delete" on a right click on a column name.
// todo(app): Deleting a column asks for confirmation first, because its cards go with it.

// Branch: feat/gui-cards
// todo(app): Let the context menu target a card too.
// todo(widgets/table): Add the "Add card" button under the last card of each column, also in an empty column.
// todo(overlays/card_form): Add the card dialog with name and description fields for create and edit.
// todo(app): Open the card context menu with "Edit" and "Delete" on a right click on a card.
// todo(app): Deleting a card asks for confirmation first.

// Branch: feat/gui-board-drag
// todo(app): Store the dragged column or card in App, with where it came from and the current drop place.
// todo(widgets/table): Start a drag on a press on a column name or a card, and report the drop place under the cursor.
// todo(app): On release, move the column or the card to the drop place; a release outside the board cancels the drag.
// todo(widgets/table): Show the dragged item and the drop place as in the mockup.

// Branch: feat/gui-save
// todo(app/save): Mark App dirty on data change.
// todo(app/save): Save on Ctrl+S and on window close.

// Branch: feat/gui-error-dialog
// todo(overlays/error): Add an error dialog with a message and caller-given buttons (load errors, save failures).
// todo(overlays/error): Add the load error variant with retry and close buttons.
// todo(app/load): On a load error, load lists again on retry, or close the application on close.
// todo(app/storage): Show an error dialog instead of panicking when LocalStorage::new fails.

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
        .title("Todify")
        // Fonts from mockups/public/fonts, the mockups' --font-family.
        // Both weights are registered because Iced falls back silently.
        .font(include_bytes!("../assets/fonts/Inter-Regular.ttf"))
        .font(include_bytes!("../assets/fonts/Inter-SemiBold.ttf"))
        .default_font(style::FONT_NORMAL)
        .window_size((style::FRAME_WIDTH, style::FRAME_HEIGHT))
        .run()
}
