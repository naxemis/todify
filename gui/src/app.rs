// Copyright (c) 2026 naxemis
// AGPL 3.0

mod autosave;
mod mode;
mod transfer;
mod warnings;

use iced::widget::{container, mouse_area, operation, space, stack, text_editor};
use iced::{
    Element, Event, Length, Point, Subscription, Task, Vector, event, keyboard, mouse, touch,
    window,
};
use std::cmp::Ordering;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;
use todify_core::errors::property_error::PropertyError;
use todify_core::errors::storage_error::StorageError;
use todify_core::errors::transfer_error::TransferError;
use todify_core::helpers::directory_sync::DirectorySync;
use todify_core::helpers::list_transfer::{ImportMode, ImportedLists, export_lists, read_lists};
use todify_core::helpers::load_outcome::LoadOutcome;
use todify_core::helpers::local_storage::LocalStorage;
use todify_core::managers::list_manager::ListManager;
use todify_core::models::card::Card;
use todify_core::models::card_sort::{CardSort, SortDirection};
use todify_core::models::list::List;
use todify_core::models::property::{OptionDraft, Property, PropertyKind};
use todify_core::models::property_value::{Priority, PropertyValue};

use crate::locale::texts;
use crate::overlays::{
    card_form, column_name, confirm, context_menu, error, import_conflict, list_name, properties,
    property_form, sort_form, toast, unsaved_changes,
};
use crate::preferences::Preferences;
use crate::screens::{home, list, settings, welcome};
use crate::style::{self, ThemeId};
use crate::widgets::button::Variant;
use autosave::AutosaveTimer;
use mode::WorkingMode;
use warnings::{Warning, WarningQueue};

/// How long a toast stays before it closes itself. An expanded one stays; the
/// full time starts again when its detail is hidden.
const TOAST_DURATION: Duration = Duration::from_secs(10);

/// How long after the last change of the lists they are saved on their own.
const AUTOSAVE_DELAY: Duration = Duration::from_secs(5);

/// How often read-only mode tries for the lock and reads the lists again on its
/// own.
const REFRESH_INTERVAL: Duration = Duration::from_secs(5);

/// Which failed refresh in a row shows a toast; the later ones are silent. Not
/// the first one: a read can fall right when the other window replaces the file.
const FAILED_REFRESHES_FOR_TOAST: u8 = 2;

#[derive(Debug, Clone)]
pub enum Message {
    /// The lists were read from disk: at startup, on a retry or when read-only
    /// mode starts.
    ListsLoaded(Result<LoadOutcome, Arc<StorageError>>),
    /// The startup snapshot of the loaded lists was written.
    StartupSnapshotSaved(Result<DirectorySync, Arc<StorageError>>),
    /// The user pressed F5 or Ctrl+R, or Cmd+R on macOS.
    RefreshRequested,
    /// Time for read-only mode to read the lists again on its own:
    /// [`REFRESH_INTERVAL`] passed or the window got the focus.
    AutoRefreshDue,
    /// A refresh of the lists ended; holds what it read first and the storage
    /// second, `None` when it did not get the lock. It is apart from
    /// `ListsLoaded`, because a failure here must not open a dialog.
    ListsRefreshed(
        Result<LoadOutcome, Arc<StorageError>>,
        Option<Arc<LocalStorage>>,
    ),
    /// The user pressed Ctrl+S, or Cmd+S on macOS.
    SaveRequested,
    /// [`AUTOSAVE_DELAY`] passed after a change of the lists; holds the number
    /// of that change.
    AutosaveDue(u64),
    /// A save of the lists ended.
    ListsSaved(Result<DirectorySync, Arc<StorageError>>),
    /// The user asked to close the window; holds its ID.
    CloseRequested(window::Id),
    /// The user closed the question about unsaved changes; the window stays.
    ClosingCancelled,
    /// The user chose to close the window without saving the changes.
    ChangesDiscarded,
    /// The user chose to save the changes and then close the window.
    SaveAndCloseRequested,
    /// The user closed the error dialog; unsaved changes stay unsaved.
    ErrorDismissed,
    /// The user asked to repeat what failed, from the error dialog.
    ErrorRetryRequested,
    /// The user chose to open the lists read-only, from the dialog of a held
    /// lock.
    ReadOnlyRequested,
    /// The user chose to start with empty lists, from the dialog of a failed
    /// load.
    WorkAnywayRequested,
    /// The user clicked "More details" or "Hide details" in the error dialog.
    ErrorDetailsToggled,
    /// The user chose to quit, from the dialog of an error that stops the
    /// start.
    QuitRequested,
    /// The user went to Home, also with "Open lists" on the Welcome screen;
    /// this clears the selected list.
    HomeOpened,
    /// The user opened Settings.
    SettingsOpened,
    /// The user clicked "← Back" on the Settings screen.
    SettingsClosed,
    /// The user chose a theme in Settings, also the one already in use.
    ThemeSelected(ThemeId),
    /// The user clicked a list in the sidebar; holds its ID.
    ListSelected(u16),
    /// The cursor moved; holds its position in the window. The context menu
    /// opens there, because a right click itself carries no position.
    CursorMoved(Point),
    /// The user right-clicked a list in the sidebar; holds its ID.
    ListMenuOpened(u16),
    /// The user clicked outside the open context menu.
    ContextMenuClosed,
    /// The user asked to create a list; opens the list name dialog.
    CreateListRequested,
    /// The user chose "Rename" in the context menu; holds the list ID.
    RenameListRequested(u16),
    /// The text in the list name field changed; holds the whole text.
    ListNameChanged(String),
    /// The user confirmed the list name dialog, with its button or Enter.
    ListFormSubmitted,
    /// The user closed the list name dialog without saving.
    ListFormCancelled,
    /// The user chose "Delete" in the context menu; holds the list ID.
    DeleteListRequested(u16),
    /// The user chose "Export" in the context menu; holds the list ID.
    ExportListRequested(u16),
    /// The user clicked "Export all" on Home.
    ExportAllRequested,
    /// The save dialog of an export closed; holds the chosen path, `None`
    /// when the user cancelled it.
    ExportPathChosen(Option<PathBuf>),
    /// The write of an export ended.
    ListsExported(Result<(), Arc<TransferError>>),
    /// The user clicked "Import" on Home.
    ImportRequested,
    /// The open dialog of an import closed; holds the chosen path, `None`
    /// when the user cancelled it.
    ImportPathChosen(Option<PathBuf>),
    /// The read of the file of an import ended; holds its lists, which are not
    /// merged yet.
    ImportRead(Result<ImportedLists, Arc<TransferError>>),
    /// The user chose "Replace" in the question about names that are already
    /// in use.
    ImportReplaceChosen,
    /// The user chose "Keep both" in that question.
    ImportKeepBothChosen,
    /// The user chose "Cancel" in that question; nothing is imported.
    ImportCancelled,
    /// The user clicked "Add column"; holds the list ID.
    CreateColumnRequested(u16),
    /// The user right-clicked a column name; holds the list ID first and the
    /// column ID second.
    ColumnMenuOpened(u16, u8),
    /// The user chose "Rename" in the column context menu; holds the list ID
    /// first and the column ID second.
    RenameColumnRequested(u16, u8),
    /// The text in the column name field changed; holds the whole text.
    ColumnNameChanged(String),
    /// The user confirmed the column name dialog, with its button or Enter.
    ColumnFormSubmitted,
    /// The user closed the column name dialog without saving.
    ColumnFormCancelled,
    /// The user chose "Delete" in the column context menu; holds the list ID
    /// first and the column ID second.
    DeleteColumnRequested(u16, u8),
    /// The user clicked "Add card"; holds the list ID first and the column ID
    /// second.
    CreateCardRequested(u16, u8),
    /// The user right-clicked a card; holds the list ID first, the column ID
    /// second and the card ID third.
    CardMenuOpened(u16, u8, u16),
    /// The user chose "Edit" in the card context menu; holds the list ID
    /// first, the column ID second and the card ID third.
    EditCardRequested(u16, u8, u16),
    /// The text in the card name field changed; holds the whole text.
    CardNameChanged(String),
    /// The user acted in the card description field; holds the editor action.
    CardDescriptionEdited(text_editor::Action),
    /// The user changed the field of a property in the card dialog; holds the
    /// property ID first and the new content of the field second.
    CardPropertyChanged(u16, FieldValue),
    /// The user confirmed the card dialog, with its button or Enter in the
    /// name field or in a text field of a property.
    CardFormSubmitted,
    /// The user closed the card dialog without saving.
    CardFormCancelled,
    /// The user chose "Delete" in the card context menu; holds the list ID
    /// first, the column ID second and the card ID third.
    DeleteCardRequested(u16, u8, u16),
    /// The user clicked "Properties"; holds the list ID.
    PropertiesRequested(u16),
    /// The user closed the Properties dialog.
    PropertiesClosed,
    /// The user clicked "Add property" in the Properties dialog.
    CreatePropertyRequested,
    /// The user clicked "Edit" next to a property; holds the property ID.
    EditPropertyRequested(u16),
    /// The user clicked "×" next to a property; holds the property ID.
    DeletePropertyRequested(u16),
    /// The text in the property name field changed; holds the whole text.
    PropertyNameChanged(String),
    /// The user chose a type in the property dialog.
    PropertyKindSelected(PropertyKind),
    /// The user clicked "Add option" in the property dialog.
    PropertyOptionAdded,
    /// The text in an option field changed; holds the position of the option
    /// first and the whole text second.
    PropertyOptionNameChanged(usize, String),
    /// The user clicked "↑" next to an option; holds its position.
    PropertyOptionMovedUp(usize),
    /// The user clicked "↓" next to an option; holds its position.
    PropertyOptionMovedDown(usize),
    /// The user clicked "×" next to an option; holds its position.
    PropertyOptionRemoved(usize),
    /// The user confirmed the property dialog, with its button or Enter.
    PropertyFormSubmitted,
    /// The user closed the property dialog without saving.
    PropertyFormCancelled,
    /// The user clicked "Sort" in the list header; holds the list ID.
    SortRequested(u16),
    /// The user chose a property in the sort dialog; holds its ID, `None` for
    /// "None".
    SortPropertySelected(Option<u16>),
    /// The user chose a direction in the sort dialog.
    SortDirectionSelected(SortDirection),
    /// The user clicked "Apply" in the sort dialog.
    SortFormSubmitted,
    /// The user closed the sort dialog without applying.
    SortFormCancelled,
    /// The user confirmed the confirm dialog.
    PendingActionConfirmed,
    /// The user closed the confirm dialog without confirming.
    PendingActionCancelled,
    /// The user pressed the left mouse button on a column name; holds the list
    /// ID first and the column ID second.
    ColumnDragStarted(u16, u8),
    /// The user pressed the left mouse button on a card; holds the list ID
    /// first, the column ID second and the card ID third.
    CardDragStarted(u16, u8, u16),
    /// The cursor entered a place on the board. Holds first the final position
    /// of a dragged column; over "Add column" it is the last position. Holds
    /// second the ID of the target column and the final position of a dragged
    /// card in it; `None` over "Add column". Positions are those in the order
    /// that the board shows during the drag, so over the dragged item itself
    /// they are its current position. In a sorted list the position of a card
    /// on the board is not its place, and only the column counts: the app
    /// chooses the place itself.
    DropPlaceHovered(u8, Option<(u8, u16)>),
    /// The cursor left the board.
    DropPlaceLeft,
    /// The user released the left mouse button or lifted a finger, anywhere:
    /// also outside the window after a press inside it.
    DragReleased,
    /// The user clicked "×" on the toast.
    ToastDismissed,
    /// The user clicked "More details" or "Hide details" on the toast.
    ToastDetailsToggled,
    /// The time of a toast ran out; holds the number of that toast.
    ToastExpired(u64),
}

pub enum Screen {
    /// The first screen of every start; it stays until the user opens the lists.
    Welcome,
    Home,
    List,
    Settings,
}

enum Error {
    /// The data folder could not be opened or created, so there is no storage
    /// and nothing was loaded.
    DataFolderUnavailable(Arc<StorageError>),
    /// Another instance holds the lock, so there is no storage and nothing was
    /// loaded.
    LockedByAnotherInstance(Arc<StorageError>),
    ListsLoadFailed(Arc<StorageError>),
    /// The lists could not be saved; the changes are only in memory.
    ListsSaveFailed(Arc<StorageError>),
    /// The export that the user asked for wrote no file.
    ListsExportFailed(Arc<TransferError>),
    /// The import that the user asked for added no list.
    ListsImportFailed(Arc<TransferError>),
}

/// The state of the open error dialog.
struct OpenError {
    /// What failed.
    error: Error,
    /// Whether the dialog shows the technical detail.
    details_expanded: bool,
}

impl OpenError {
    /// The dialog for `error` with its detail hidden, so a new error never
    /// starts expanded.
    fn new(error: Error) -> Self {
        Self {
            error,
            details_expanded: false,
        }
    }
}

/// What the list name dialog does when it is submitted.
pub(crate) enum ListFormMode {
    /// Adds a new list.
    Create,
    /// Holds the ID of the renamed list.
    Rename(u16),
}

/// The state of the open list name dialog.
pub(crate) struct ListForm {
    /// Whether the dialog creates a list or renames one.
    pub(crate) mode: ListFormMode,
    /// The text in the field, not yet saved to the lists.
    pub(crate) name: String,
}

/// What the column name dialog does when it is submitted.
pub(crate) enum ColumnFormMode {
    /// Holds the ID of the list that gets the new column.
    Create(u16),
    /// Holds the list ID first and the ID of the renamed column second.
    Rename(u16, u8),
}

/// The state of the open column name dialog.
pub(crate) struct ColumnForm {
    /// Whether the dialog creates a column or renames one.
    pub(crate) mode: ColumnFormMode,
    /// The text in the field, not yet saved to the lists.
    pub(crate) name: String,
}

/// What the card dialog does when it is submitted.
pub(crate) enum CardFormMode {
    /// Holds the ID of the list and of the column that get the new card.
    Create(u16, u8),
    /// Holds the list ID first, the column ID second and the ID of the edited
    /// card third.
    Edit(u16, u8, u16),
}

/// The state of the open card dialog.
pub(crate) struct CardForm {
    /// Whether the dialog creates a card or edits one.
    pub(crate) mode: CardFormMode,
    /// The text in the name field, not yet saved to the lists.
    pub(crate) name: String,
    /// The text of the description field, not yet saved to the lists. It is
    /// the state of the `text_editor` widget, which the view only borrows.
    pub(crate) description: text_editor::Content,
    /// The fields of the properties of the list, by property ID, not yet saved
    /// to the lists. Their names, types and options stay in the list.
    pub(crate) fields: BTreeMap<u16, PropertyField>,
}

/// The field of one property in the card dialog.
pub(crate) struct PropertyField {
    /// What the field holds.
    pub(crate) value: FieldValue,
    /// Why the last submit rejected the field. The next change of the field
    /// clears it.
    pub(crate) error: Option<PropertyError>,
}

/// What a property field of the card dialog holds. It is not a `PropertyValue`:
/// a field can be empty, or hold a text that is no number or date yet.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum FieldValue {
    /// The text of a text, number or date field.
    Text(String),
    /// The chosen priority, `None` for "None".
    Priority(Option<Priority>),
    /// Whether the box is checked.
    Checked(bool),
    /// The ID of the chosen option, `None` for "None".
    Choice(Option<u16>),
}

impl FieldValue {
    /// The content of the field of `property` on a card with `value`. Without a
    /// value the field is empty, and also with one of another type or of an
    /// option that the property does not have.
    fn new(property: &Property, value: Option<&PropertyValue>) -> Self {
        match (property.get_kind(), value) {
            (PropertyKind::Text, Some(PropertyValue::Text(text))) => Self::Text(text.clone()),
            (PropertyKind::Number, Some(PropertyValue::Number(number))) => {
                Self::Text(number.to_string())
            }
            // A date writes itself as `YYYY-MM-DD`, the way core reads it.
            (PropertyKind::Date, Some(PropertyValue::Date(date))) => Self::Text(date.to_string()),
            (PropertyKind::Text | PropertyKind::Number | PropertyKind::Date, _) => {
                Self::Text(String::new())
            }
            (PropertyKind::Priority, Some(&PropertyValue::Priority(priority))) => {
                Self::Priority(Some(priority))
            }
            (PropertyKind::Priority, _) => Self::Priority(None),
            (PropertyKind::Bool, value) => Self::Checked(value == Some(&PropertyValue::Bool(true))),
            (PropertyKind::Choice, Some(&PropertyValue::Choice(id)))
                if property.get_option_by_id(id).is_some() =>
            {
                Self::Choice(Some(id))
            }
            (PropertyKind::Choice, _) => Self::Choice(None),
        }
    }

    /// The value to save for a property of `kind`, `None` to save none. Fails
    /// for a text that is not a number or a date where one is needed.
    fn to_property_value(
        &self,
        kind: PropertyKind,
    ) -> Result<Option<PropertyValue>, PropertyError> {
        match *self {
            // `parse` also trims the text, which saving a value does not.
            Self::Text(ref text) => PropertyValue::parse(kind, text),
            Self::Priority(priority) => Ok(priority.map(PropertyValue::Priority)),
            // Core saves `false` as no value.
            Self::Checked(checked) => Ok(Some(PropertyValue::Bool(checked))),
            Self::Choice(option_id) => Ok(option_id.map(PropertyValue::Choice)),
        }
    }
}

/// What the property dialog does when it is submitted.
pub(crate) enum PropertyFormMode {
    /// Adds a new property.
    Create,
    /// Holds the ID of the edited property.
    Edit(u16),
}

/// The state of the open property dialog.
pub(crate) struct PropertyForm {
    /// Whether the dialog creates a property or edits one.
    pub(crate) mode: PropertyFormMode,
    /// The text in the name field, not yet saved to the lists.
    pub(crate) name: String,
    /// The type chosen for a new property, or the type of the edited one.
    pub(crate) kind: PropertyKind,
    /// The options in their order, not yet saved to the lists. Only a choice
    /// uses them; they stay while another type is chosen.
    pub(crate) options: Vec<OptionDraft>,
    /// Why core rejected the last submit. The next change of the dialog clears
    /// it.
    pub(crate) error: Option<PropertyError>,
}

/// The state of the open Properties dialog.
pub(crate) struct PropertiesDialog {
    /// The ID of the list whose properties it shows.
    pub(crate) list_id: u16,
    /// The property dialog, which is shown instead of the Properties dialog
    /// while it is open, so there are never two backdrops.
    pub(crate) form: Option<PropertyForm>,
}

/// The state of the open sort dialog.
pub(crate) struct SortForm {
    /// The ID of the list that it sorts.
    pub(crate) list_id: u16,
    /// The ID of the property to sort by, `None` for "None".
    pub(crate) property_id: Option<u16>,
    /// The chosen direction. It stays while "None" is chosen, when the dialog
    /// does not show it.
    pub(crate) direction: SortDirection,
}

/// What the context menu acts on.
pub(crate) enum MenuTarget {
    /// Holds the ID of the list.
    List(u16),
    /// Holds the ID of the column and of its list, because column IDs are
    /// unique only within a list.
    Column { list_id: u16, column_id: u8 },
    /// Holds the ID of the card, of its column and of its list, because card
    /// IDs are unique only within a column.
    Card {
        list_id: u16,
        column_id: u8,
        card_id: u16,
    },
}

/// The open context menu.
pub(crate) struct ContextMenu {
    /// What the menu acts on.
    pub(crate) target: MenuTarget,
    /// Where the menu opens: the cursor position when it was opened, not the
    /// current one.
    pub(crate) position: Point,
}

/// The action that the confirm dialog approves; the dialog itself does not
/// see it.
#[expect(
    clippy::enum_variant_names,
    reason = "Every pending action is a deletion so far, and the prefix says so"
)]
pub(crate) enum PendingAction {
    /// Holds the ID of the list to delete.
    DeleteList(u16),
    /// Holds the ID of the column to delete and of its list.
    DeleteColumn { list_id: u16, column_id: u8 },
    /// Holds the ID of the card to delete, of its column and of its list.
    DeleteCard {
        list_id: u16,
        column_id: u8,
        card_id: u16,
    },
    /// Holds the ID of the property to delete and of its list.
    DeleteProperty { list_id: u16, property_id: u16 },
    /// The property dialog drops options that cards use. Holds the number of
    /// those cards; what to save stays in that dialog.
    DeletePropertyOptions { card_count: usize },
}

/// What the open file dialog of the system is for.
enum FileDialog {
    /// Holds the lists to export, as they were when the user asked.
    Export(ListManager),
    /// Holds nothing: what an import adds is in the file that the user picks.
    Import,
}

/// The open question about unsaved changes, asked before the window closes.
struct CloseQuestion {
    /// The ID of the window to close.
    window_id: window::Id,
    /// Whether it is asked because a save failed.
    save_failed: bool,
}

/// The dragged column or card, where it comes from and where it would be
/// dropped. A drop place holds the final position of the dragged item, the one
/// that core takes. `None` means that the cursor is outside the board, and then
/// the item is shown at its original place.
pub(crate) enum Drag {
    /// A dragged column.
    Column {
        list_id: u16,
        column_id: u8,
        /// The final position of the column, from 0 to the number of columns
        /// minus 1. `None` when the cursor is outside the board.
        drop_index: Option<u8>,
    },
    /// A dragged card.
    Card {
        list_id: u16,
        /// The column that the card comes from.
        column_id: u8,
        card_id: u16,
        /// The ID of the target column first and the final position of the
        /// card in it second: from 0 to the number of its cards minus 1 in the
        /// source column, from 0 to the number of its cards in another one.
        /// In a sorted list it is not where the cursor is, but what
        /// [`sorted_drop_place`] gives. `None` when the cursor is outside the
        /// board.
        target: Option<(u8, u16)>,
    },
}

pub struct App {
    /// `None` when the storage could not be opened, also because another
    /// instance holds the lock; every load in normal mode tries to open it
    /// again. Always `None` in read-only mode: the refresh that gets the lock
    /// stores it here and ends that mode.
    local_storage: Option<Arc<LocalStorage>>,
    /// What the window may do with the lists.
    mode: WorkingMode,
    current_screen: Screen,
    lists: Option<ListManager>,
    /// Whether the lists differ from the data last handed off for saving.
    dirty: bool,
    /// Whether a save is running. Only one may run at a time, because every
    /// save writes the same temporary file.
    save_in_progress: bool,
    /// Whether the user asked for the running save. Its failure then opens a
    /// dialog; the failure of an autosave only shows a toast. It stays set for
    /// the save that follows at once, because the request may have been for the
    /// newer changes.
    save_requested: bool,
    /// The countdown to the next autosave.
    autosave: AutosaveTimer,
    /// Whether a refresh is running. No other one starts until it ends.
    refresh_in_progress: bool,
    /// The number of failed refreshes in a row, which decides whether a failure
    /// shows a toast. A refresh that the user asked for starts one short of it.
    failed_refreshes: u8,
    /// The ID of the window that the user asked to close and that waits for
    /// the running save to end.
    pending_close: Option<window::Id>,
    /// The question about unsaved changes, when it is open.
    close_question: Option<CloseQuestion>,
    /// The warnings for the toast, the visible one first.
    warnings: WarningQueue,
    /// The error dialog, when it is open.
    current_error: Option<OpenError>,
    /// The ID of the list shown on the List screen. It lives here, not in
    /// `Screen::List`, so it survives going to another screen and back.
    selected_list: Option<u16>,
    /// What the user chose in Settings.
    preferences: Preferences,
    /// The path of `lists.json`, which Settings shows and next to which the
    /// preferences are saved. `None` when the data folder could not be found.
    lists_path: Option<PathBuf>,
    /// The list name dialog, when it is open.
    list_form: Option<ListForm>,
    /// The column name dialog, when it is open.
    column_form: Option<ColumnForm>,
    /// The card dialog, when it is open.
    card_form: Option<CardForm>,
    /// The Properties dialog, when it is open, with the property dialog in it.
    properties_dialog: Option<PropertiesDialog>,
    /// The sort dialog, when it is open.
    sort_form: Option<SortForm>,
    /// The last known cursor position in the window, kept to place the
    /// context menu and to measure the cursor movement.
    cursor_position: Point,
    /// The last cursor movement: the newest position minus the previous one.
    /// During a drag its direction decides which drop places are accepted.
    cursor_movement: Vector,
    /// The context menu, when it is open.
    context_menu: Option<ContextMenu>,
    /// The action waiting for confirmation, when the confirm dialog is open.
    pending_action: Option<PendingAction>,
    /// The column or card being dragged, from the press on it to the release.
    drag: Option<Drag>,
    /// The file dialog of the system, from the request for it to its answer.
    /// Only one may be open, because not every system blocks the window under
    /// it.
    file_dialog: Option<FileDialog>,
    /// Whether the file of an import is being read. No other import starts
    /// until the read ends.
    import_read_in_progress: bool,
    /// The lists of a read file that wait for the answer about their names,
    /// which lists of the app already have. While it is open, no other import
    /// starts, so it cannot replace these lists.
    pending_import: Option<ImportedLists>,
}

impl App {
    pub fn new() -> (Self, Task<Message>) {
        let mut app = Self::initial();
        // Without the error: the load below shows its own dialog for it.
        app.lists_path = LocalStorage::default_lists_path().ok();
        // Before the first frame, so it never shows another theme. It takes no
        // lock, so it also works while another window holds it.
        app.load_preferences();
        let load_lists_task = app.load_lists_task();

        (app, load_lists_task)
    }

    /// The state before the first load. It reads nothing from disk, so tests
    /// can use it.
    fn initial() -> Self {
        Self {
            local_storage: None,
            mode: WorkingMode::Normal,
            current_screen: Screen::Welcome,
            lists: None,
            dirty: false,
            save_in_progress: false,
            save_requested: false,
            autosave: AutosaveTimer::default(),
            refresh_in_progress: false,
            failed_refreshes: 0,
            pending_close: None,
            close_question: None,
            warnings: WarningQueue::default(),
            current_error: None,
            selected_list: None,
            preferences: Preferences::default(),
            lists_path: None,
            list_form: None,
            column_form: None,
            card_form: None,
            properties_dialog: None,
            sort_form: None,
            cursor_position: Point::ORIGIN,
            cursor_movement: Vector::ZERO,
            context_menu: None,
            pending_action: None,
            drag: None,
            file_dialog: None,
            import_read_in_progress: false,
            pending_import: None,
        }
    }

    pub fn update(&mut self, message: Message) -> Task<Message> {
        // Stops here what the mode does not allow, so no arm below checks it.
        if !self.mode.allows(&message) {
            return Task::none();
        }

        match message {
            Message::ListsLoaded(Ok(load_outcome)) => match load_outcome {
                LoadOutcome::Loaded(manager) => {
                    let manager_clone = manager.clone();
                    self.lists = Some(manager);
                    self.startup_snapshot_task(manager_clone)
                }
                LoadOutcome::Recovered {
                    manager,
                    kept_corrupt,
                    directory_sync,
                    ..
                } => {
                    let manager_clone = manager.clone();
                    self.lists = Some(manager);
                    self.warnings.push(Warning::ListsRecovered(kept_corrupt));
                    // That toast already tells that `lists.json` is unusable, so
                    // the automatic refresh stays silent about it.
                    self.failed_refreshes = FAILED_REFRESHES_FOR_TOAST;
                    self.warn_on_failed_sync(directory_sync);
                    self.startup_snapshot_task(manager_clone)
                }
                LoadOutcome::Missing => {
                    self.lists = Some(ListManager::new());
                    Task::none()
                }
            },
            Message::ListsLoaded(Err(error)) => {
                let from_arc = Error::ListsLoadFailed(error);
                let to_option = Some(OpenError::new(from_arc));

                self.current_error = to_option;

                Task::none()
            }
            Message::StartupSnapshotSaved(Ok(directory_sync)) => {
                self.warn_on_failed_sync(directory_sync);
                Task::none()
            }
            Message::StartupSnapshotSaved(Err(error)) => {
                self.warnings.push(Warning::StartupSnapshotFailed(error));
                Task::none()
            }
            Message::RefreshRequested => {
                // The user asked, so a failure must show at once. Also while a
                // refresh is running: its result answers the key too.
                if self.can_refresh() {
                    self.failed_refreshes = FAILED_REFRESHES_FOR_TOAST - 1;
                }

                self.refresh_lists_task()
            }
            Message::AutoRefreshDue => self.refresh_lists_task(),
            Message::ListsRefreshed(result, storage) => self.finish_refresh(result, storage),
            Message::SaveRequested => self.requested_save_task(),
            // The number is checked, because the message may have been on the
            // way while the countdown stopped or started again, or while the
            // question about unsaved changes opened.
            Message::AutosaveDue(number) => {
                if self.autosave_number() == Some(number) {
                    self.save_lists_task()
                } else {
                    Task::none()
                }
            }
            Message::ListsSaved(Ok(directory_sync)) => {
                self.save_in_progress = false;
                self.warn_on_failed_sync(directory_sync);
                // Also when another save starts right below: the toast would
                // already be untrue.
                self.warnings.remove_autosave_failure();

                if matches!(
                    self.current_error,
                    Some(OpenError {
                        error: Error::ListsSaveFailed(_),
                        ..
                    })
                ) {
                    self.current_error = None;
                }

                // An open question about unsaved changes is out of date: they
                // are saved now, or the rest is saved right below.
                self.close_question = None;

                // The lists changed while this save ran, so they are saved
                // again, and a waiting close waits for that save.
                if self.dirty {
                    return self.save_lists_task();
                }

                self.save_requested = false;

                match self.pending_close.take() {
                    Some(window_id) => window::close(window_id),
                    None => Task::none(),
                }
            }
            Message::ListsSaved(Err(error)) => {
                self.save_in_progress = false;
                self.dirty = true;
                // A change made while this save ran has started a countdown. It
                // stops too: after a failure that lasts, autosave would only
                // fail again. The next change starts it.
                self.autosave.stop();
                // Taken before the branches, so none of them can leave it set
                // for a later autosave.
                let save_requested = std::mem::take(&mut self.save_requested);

                // The question about unsaved changes, when there is one, is
                // the only place that tells about the failure: an error kept
                // here would show a second dialog after "Cancel".
                // `take`, so a later successful save does not close the window
                // unexpectedly.
                if let Some(window_id) = self.pending_close.take() {
                    self.close_question = Some(CloseQuestion {
                        window_id,
                        save_failed: true,
                    });
                    self.current_error = None;
                } else if let Some(question) = &mut self.close_question {
                    question.save_failed = true;
                    self.current_error = None;
                } else if save_requested {
                    // No automatic retry: a lasting failure would loop forever.
                    self.current_error = Some(OpenError::new(Error::ListsSaveFailed(error)));
                } else {
                    // An autosave: a dialog would interrupt the user, so a toast
                    // tells. Here too nothing retries until the next change.
                    self.warnings.push(Warning::AutosaveFailed(error));
                }

                Task::none()
            }
            Message::CloseRequested(window_id) => {
                // The open question already waits for the user's answer.
                if self.close_question.is_some() {
                    return Task::none();
                }

                // A running save goes first, also with newer changes: its
                // result decides whether to close, save again or ask.
                if self.save_in_progress {
                    self.pending_close = Some(window_id);
                } else if self.dirty {
                    // The question replaces the dialog of a failed save, so
                    // there are never two dialogs about the same changes.
                    self.current_error = None;
                    self.close_question = Some(CloseQuestion {
                        window_id,
                        save_failed: false,
                    });
                } else {
                    // Also the case of lists that are not loaded: they cannot
                    // change.
                    return window::close(window_id);
                }

                Task::none()
            }
            Message::ClosingCancelled => {
                self.close_question = None;
                Task::none()
            }
            Message::ChangesDiscarded => match self.close_question.take() {
                Some(question) => window::close(question.window_id),
                None => Task::none(),
            },
            Message::SaveAndCloseRequested => {
                let Some(question) = self.close_question.take() else {
                    return Task::none();
                };

                self.pending_close = Some(question.window_id);
                // Starts nothing when a save is already running; the window
                // then waits for that one.
                self.requested_save_task()
            }
            Message::ErrorDismissed => {
                self.current_error = None;
                Task::none()
            }
            // `take` closes the dialog at once, so a second click finds nothing
            // to repeat; a new failure opens it again.
            Message::ErrorRetryRequested => {
                match self.current_error.take().map(|open| open.error) {
                    Some(Error::ListsSaveFailed(_)) => self.requested_save_task(),
                    // Their dialogs have no "Retry": the user starts an export
                    // or an import anew.
                    Some(Error::ListsExportFailed(_) | Error::ListsImportFailed(_)) => Task::none(),
                    Some(
                        Error::DataFolderUnavailable(_)
                        | Error::LockedByAnotherInstance(_)
                        | Error::ListsLoadFailed(_),
                    ) => self.load_lists_task(),
                    None => Task::none(),
                }
            }
            Message::ReadOnlyRequested => {
                // Only the dialog of a held lock leads to read-only mode, also
                // when the message comes without it.
                if !matches!(
                    self.current_error,
                    Some(OpenError {
                        error: Error::LockedByAnotherInstance(_),
                        ..
                    })
                ) {
                    return Task::none();
                }

                self.current_error = None;
                // Set first: the load below depends on it.
                self.mode = WorkingMode::ReadOnly;
                self.load_lists_task()
            }
            // Sets no `dirty`: until the user changes something, the file stays
            // as it is. Takes no startup snapshot: it would overwrite that
            // backup with empty lists.
            Message::WorkAnywayRequested => {
                // Checked here too, so the message cannot close another error
                // or replace the lists when no such dialog is open.
                if let Some(OpenError {
                    error: Error::ListsLoadFailed(storage_error),
                    ..
                }) = &self.current_error
                    && can_work_anyway(storage_error)
                {
                    self.current_error = None;
                    self.lists = Some(ListManager::new());
                }

                Task::none()
            }
            Message::ErrorDetailsToggled => {
                if let Some(open_error) = &mut self.current_error {
                    open_error.details_expanded = !open_error.details_expanded;
                }
                Task::none()
            }
            // Only the errors that stop the start send it. The lists are not
            // loaded then, so there are no unsaved changes to ask about.
            Message::QuitRequested => iced::exit(),
            Message::HomeOpened => {
                self.current_screen = Screen::Home;
                self.selected_list = None;
                self.close_forms_and_drag();
                Task::none()
            }
            Message::SettingsOpened => {
                self.current_screen = Screen::Settings;
                self.close_forms_and_drag();
                Task::none()
            }
            Message::SettingsClosed => {
                // The selection stays, so it also tells where Settings was
                // opened from: Home clears it.
                self.current_screen = match self.selected_list {
                    Some(_) => Screen::List,
                    None => Screen::Home,
                };
                Task::none()
            }
            Message::ThemeSelected(theme) => {
                self.preferences.theme = theme;
                // Also for the theme already in use: that is how a failed save
                // is retried.
                self.save_preferences();
                Task::none()
            }
            Message::ListSelected(list_id) => {
                self.selected_list = Some(list_id);
                self.current_screen = Screen::List;
                self.close_forms_and_drag();
                Task::none()
            }
            Message::CursorMoved(position) => {
                self.cursor_movement = position - self.cursor_position;
                self.cursor_position = position;
                Task::none()
            }
            Message::ListMenuOpened(list_id) => {
                self.context_menu = Some(ContextMenu {
                    target: MenuTarget::List(list_id),
                    position: self.cursor_position,
                });
                Task::none()
            }
            Message::ContextMenuClosed => {
                self.context_menu = None;
                Task::none()
            }
            Message::CreateListRequested => {
                self.list_form = Some(ListForm {
                    mode: ListFormMode::Create,
                    name: String::new(),
                });
                operation::focus(list_name::LIST_NAME_ID)
            }
            Message::RenameListRequested(list_id) => self.request_list_rename(list_id),
            Message::ListNameChanged(name) => {
                if let Some(form) = &mut self.list_form {
                    form.name = name;
                }
                Task::none()
            }
            Message::ListFormSubmitted => {
                self.submit_list_form();
                Task::none()
            }
            Message::ListFormCancelled => {
                self.list_form = None;
                Task::none()
            }
            Message::DeleteListRequested(list_id) => {
                self.context_menu = None;
                self.pending_action = Some(PendingAction::DeleteList(list_id));
                Task::none()
            }
            Message::ExportListRequested(list_id) => self.request_list_export(list_id),
            Message::ExportAllRequested => self.request_export_of_all(),
            Message::ExportPathChosen(path) => self.export_task(path),
            // The file is where the user put it, so there is nothing to tell.
            Message::ListsExported(Ok(())) => Task::none(),
            Message::ListsExported(Err(error)) => {
                self.current_error = Some(OpenError::new(Error::ListsExportFailed(error)));
                Task::none()
            }
            Message::ImportRequested => self.request_import(),
            Message::ImportPathChosen(path) => self.read_import_task(path),
            // The new lists show in the sidebar, so there is nothing to tell.
            Message::ImportRead(Ok(imported)) => {
                self.import_read_in_progress = false;
                self.receive_imported_lists(imported);
                Task::none()
            }
            Message::ImportRead(Err(error)) => {
                self.import_read_in_progress = false;
                self.current_error = Some(OpenError::new(Error::ListsImportFailed(error)));
                Task::none()
            }
            Message::ImportReplaceChosen => {
                self.answer_import_question(ImportMode::ReplaceSameName);
                Task::none()
            }
            Message::ImportKeepBothChosen => {
                self.answer_import_question(ImportMode::KeepBoth);
                Task::none()
            }
            Message::ImportCancelled => {
                self.pending_import.take();
                Task::none()
            }
            Message::CreateColumnRequested(list_id) => {
                self.column_form = Some(ColumnForm {
                    mode: ColumnFormMode::Create(list_id),
                    name: String::new(),
                });
                operation::focus(column_name::COLUMN_NAME_ID)
            }
            Message::ColumnMenuOpened(list_id, column_id) => {
                self.context_menu = Some(ContextMenu {
                    target: MenuTarget::Column { list_id, column_id },
                    position: self.cursor_position,
                });
                Task::none()
            }
            Message::RenameColumnRequested(list_id, column_id) => {
                self.request_column_rename(list_id, column_id)
            }
            Message::ColumnNameChanged(name) => {
                if let Some(form) = &mut self.column_form {
                    form.name = name;
                }
                Task::none()
            }
            Message::ColumnFormSubmitted => {
                self.submit_column_form();
                Task::none()
            }
            Message::ColumnFormCancelled => {
                self.column_form = None;
                Task::none()
            }
            Message::DeleteColumnRequested(list_id, column_id) => {
                self.context_menu = None;
                self.pending_action = Some(PendingAction::DeleteColumn { list_id, column_id });
                Task::none()
            }
            Message::CreateCardRequested(list_id, column_id) => {
                let fields = self
                    .lists
                    .as_ref()
                    .and_then(|lists| lists.get_by_id(list_id))
                    .map(|list| property_fields(list, None))
                    .unwrap_or_default();

                self.card_form = Some(CardForm {
                    mode: CardFormMode::Create(list_id, column_id),
                    name: String::new(),
                    description: text_editor::Content::new(),
                    fields,
                });
                operation::focus(card_form::CARD_NAME_ID)
            }
            Message::CardMenuOpened(list_id, column_id, card_id) => {
                self.context_menu = Some(ContextMenu {
                    target: MenuTarget::Card {
                        list_id,
                        column_id,
                        card_id,
                    },
                    position: self.cursor_position,
                });
                Task::none()
            }
            Message::EditCardRequested(list_id, column_id, card_id) => {
                self.request_card_edit(list_id, column_id, card_id)
            }
            Message::CardNameChanged(name) => {
                if let Some(form) = &mut self.card_form {
                    form.name = name;
                }
                Task::none()
            }
            Message::CardDescriptionEdited(action) => {
                if let Some(form) = &mut self.card_form {
                    form.description.perform(action);
                }
                Task::none()
            }
            Message::CardPropertyChanged(property_id, value) => {
                if let Some(form) = &mut self.card_form
                    && let Some(field) = form.fields.get_mut(&property_id)
                {
                    *field = PropertyField { value, error: None };
                }
                Task::none()
            }
            Message::CardFormSubmitted => {
                self.submit_card_form();
                Task::none()
            }
            Message::CardFormCancelled => {
                self.card_form = None;
                Task::none()
            }
            Message::DeleteCardRequested(list_id, column_id, card_id) => {
                self.context_menu = None;
                self.pending_action = Some(PendingAction::DeleteCard {
                    list_id,
                    column_id,
                    card_id,
                });
                Task::none()
            }
            Message::PropertiesRequested(list_id) => {
                self.properties_dialog = Some(PropertiesDialog {
                    list_id,
                    form: None,
                });
                Task::none()
            }
            Message::PropertiesClosed => {
                self.properties_dialog = None;
                Task::none()
            }
            Message::CreatePropertyRequested => self.request_property_creation(),
            Message::EditPropertyRequested(property_id) => self.request_property_edit(property_id),
            Message::DeletePropertyRequested(property_id) => {
                if let Some(dialog) = &self.properties_dialog {
                    self.pending_action = Some(PendingAction::DeleteProperty {
                        list_id: dialog.list_id,
                        property_id,
                    });
                }
                Task::none()
            }
            Message::PropertyNameChanged(name) => {
                if let Some(form) = self.edit_property_form() {
                    form.name = name;
                }
                Task::none()
            }
            Message::PropertyKindSelected(kind) => {
                if let Some(form) = self.edit_property_form() {
                    form.kind = kind;
                }
                Task::none()
            }
            Message::PropertyOptionAdded => self.add_property_option(),
            Message::PropertyOptionNameChanged(index, name) => {
                if let Some(form) = self.edit_property_form()
                    && let Some(option) = form.options.get_mut(index)
                {
                    option.name = name;
                }
                Task::none()
            }
            Message::PropertyOptionMovedUp(index) => {
                // The first option has none above it.
                if let Some(upper) = index.checked_sub(1) {
                    self.swap_property_options(upper);
                }
                Task::none()
            }
            Message::PropertyOptionMovedDown(index) => {
                self.swap_property_options(index);
                Task::none()
            }
            Message::PropertyOptionRemoved(index) => {
                if let Some(form) = self.edit_property_form()
                    && index < form.options.len()
                {
                    form.options.remove(index);
                }
                Task::none()
            }
            Message::PropertyFormSubmitted => {
                self.submit_property_form();
                Task::none()
            }
            Message::PropertyFormCancelled => {
                if let Some(dialog) = &mut self.properties_dialog {
                    dialog.form = None;
                }
                Task::none()
            }
            Message::SortRequested(list_id) => {
                self.request_sort(list_id);
                Task::none()
            }
            Message::SortPropertySelected(property_id) => {
                if let Some(form) = &mut self.sort_form {
                    form.property_id = property_id;
                }
                Task::none()
            }
            Message::SortDirectionSelected(direction) => {
                if let Some(form) = &mut self.sort_form {
                    form.direction = direction;
                }
                Task::none()
            }
            Message::SortFormSubmitted => {
                self.submit_sort_form();
                Task::none()
            }
            Message::SortFormCancelled => {
                self.sort_form = None;
                Task::none()
            }
            Message::PendingActionConfirmed => {
                self.confirm_pending_action();
                Task::none()
            }
            Message::PendingActionCancelled => {
                self.pending_action = None;
                Task::none()
            }
            Message::ColumnDragStarted(list_id, column_id) => {
                self.start_column_drag(list_id, column_id);
                Task::none()
            }
            Message::CardDragStarted(list_id, column_id, card_id) => {
                self.start_card_drag(list_id, column_id, card_id);
                Task::none()
            }
            Message::DropPlaceHovered(column_index, card_target) => {
                self.hover_drop_place(column_index, card_target);
                Task::none()
            }
            Message::DropPlaceLeft => {
                match &mut self.drag {
                    Some(Drag::Column { drop_index, .. }) => *drop_index = None,
                    Some(Drag::Card { target, .. }) => *target = None,
                    None => {}
                }
                Task::none()
            }
            Message::DragReleased => {
                self.finish_drag();
                Task::none()
            }
            Message::ToastDismissed => {
                self.warnings.dismiss();
                Task::none()
            }
            Message::ToastDetailsToggled => {
                self.warnings.toggle_details();
                Task::none()
            }
            Message::ToastExpired(number) => {
                self.warnings.expire(number);
                Task::none()
            }
        }
    }

    /// The title of the window: the app name and, when there is something to
    /// tell, the save status. A running save goes first, also with newer
    /// changes: they are saved right after it.
    pub fn title(&self) -> String {
        let title = if self.save_in_progress {
            &texts().window.saving
        } else if self.dirty {
            &texts().window.unsaved
        } else {
            &texts().app_name
        };

        title.clone()
    }

    /// The timer of the visible toast, unless its detail is expanded, the
    /// countdown to an autosave, unless the question about unsaved changes is
    /// open, the automatic refresh of read-only mode, and the events that no
    /// widget reports: the release that ends a drag, the keyboard shortcuts and
    /// the request to close the window. A release comes from here, not from a
    /// `mouse_area`, which stays silent when the cursor is outside it, also
    /// outside the window. It listens without a drag too: a quick click can
    /// press and release before a new subscription starts.
    pub fn subscription(&self) -> Subscription<Message> {
        // The number is part of the identity of the timer: a new toast starts a
        // new timer with the full time, and the timer of a closed one stops.
        // Expanding the detail stops the timer too, and hiding it starts a new
        // one, again with the full time. It waits for the lists, because no
        // toast shows without them: a warning from the start would run out
        // behind the dialog of a held lock or of a failed load.
        let toast_timer = match self
            .warnings
            .timer_number()
            .filter(|_| self.lists.is_some())
        {
            Some(number) => iced::time::every(TOAST_DURATION)
                .with(number)
                .map(|(number, _)| Message::ToastExpired(number)),
            None => Subscription::none(),
        };

        // As above: a change starts a new timer with the full time. So does
        // closing the question about unsaved changes, because the timer stops
        // while the question is open.
        let autosave_timer = match self.autosave_number() {
            Some(number) => iced::time::every(AUTOSAVE_DELAY)
                .with(number)
                .map(|(number, _)| Message::AutosaveDue(number)),
            None => Subscription::none(),
        };

        // The timer runs also without the focus, because both windows can be
        // side by side.
        let auto_refresh = if self.can_refresh() {
            Subscription::batch([
                iced::time::every(REFRESH_INTERVAL).map(|_| Message::AutoRefreshDue),
                event::listen_with(focus_message),
            ])
        } else {
            Subscription::none()
        };

        Subscription::batch([
            event::listen_with(release_message),
            event::listen_with(shortcut_message),
            window::close_requests().map(Message::CloseRequested),
            toast_timer,
            autosave_timer,
            auto_refresh,
        ])
    }

    /// The number of the autosave countdown that may end now. `None` when none
    /// is running, and while the question about unsaved changes is open: a save
    /// then would close it under the cursor, or write the changes that the user
    /// wants to discard.
    fn autosave_number(&self) -> Option<u64> {
        self.autosave
            .number()
            .filter(|_| self.close_question.is_none())
    }

    pub fn view(&self) -> Element<'_, Message> {
        let palette = self.preferences.theme.palette();

        let content: Element<'_, Message> = match &self.lists {
            Some(lists) => self.window_content(lists),
            // Without lists there is the Welcome screen as loading, and over it
            // the error that stopped the start.
            None => {
                let mut layers = stack![welcome::view(palette, true)];

                if let Some(layer) = self.error_layer() {
                    layers = layers.push(layer);
                }

                layers.into()
            }
        };

        container(content)
            .width(Length::Fill)
            .height(Length::Fill)
            .style(move |_theme| style::container::window(palette))
            .into()
    }

    /// The current screen with the toast, the open menu and dialogs over it.
    fn window_content<'a>(&'a self, lists: &'a ListManager) -> Element<'a, Message> {
        let palette = self.preferences.theme.palette();
        let read_only = self.mode == WorkingMode::ReadOnly;

        let screen = match self.current_screen {
            Screen::Welcome => welcome::view(palette, false),
            Screen::Home => home::view(palette, lists, read_only),
            Screen::List => list::view(
                palette,
                lists,
                self.selected_list,
                self.drag.as_ref(),
                read_only,
            ),
            Screen::Settings => {
                settings::view(palette, self.preferences.theme, self.lists_path.as_deref())
            }
        };

        // The toast is under the menu and the dialogs, so it never covers their
        // buttons. Its layer is there without a toast too: `stack` matches the
        // state of the layers by their index, so a toast that expires would
        // move an open form and take the focus from its input.
        let toast = match self.warnings.current() {
            Some(warning) => {
                let (title, message) = warning.text();
                toast::view(
                    palette,
                    title,
                    message,
                    warning.detail(),
                    self.warnings.details_expanded(),
                    Message::ToastDetailsToggled,
                    Message::ToastDismissed,
                )
            }
            None => space().into(),
        };

        // The stack is there without a menu too: a different root widget would
        // reset the state of the screen, such as the scroll of the sidebar.
        let mut layers = stack![screen, toast]
            .width(Length::Fill)
            .height(Length::Fill);

        if let Some(menu) = &self.context_menu {
            let items = match menu.target {
                MenuTarget::List(list_id) => list_menu_items(list_id, self.mode),
                MenuTarget::Column { list_id, column_id } => vec![
                    (
                        "Rename",
                        context_menu::ItemKind::Normal,
                        Message::RenameColumnRequested(list_id, column_id),
                    ),
                    (
                        "Delete",
                        context_menu::ItemKind::Danger,
                        Message::DeleteColumnRequested(list_id, column_id),
                    ),
                ],
                MenuTarget::Card {
                    list_id,
                    column_id,
                    card_id,
                } => vec![
                    (
                        "Edit",
                        context_menu::ItemKind::Normal,
                        Message::EditCardRequested(list_id, column_id, card_id),
                    ),
                    (
                        "Delete",
                        context_menu::ItemKind::Danger,
                        Message::DeleteCardRequested(list_id, column_id, card_id),
                    ),
                ],
            };

            layers = layers.push(context_menu::view(
                palette,
                items,
                menu.position,
                Message::ContextMenuClosed,
            ));
        }

        // The form dialogs are above the menu, so they cover the menu too.
        if let Some(form) = &self.list_form {
            layers = layers.push(list_name::view(palette, form));
        }

        if let Some(form) = &self.column_form {
            layers = layers.push(column_name::view(palette, form));
        }

        if let Some(form) = &self.card_form {
            let (CardFormMode::Create(list_id, _) | CardFormMode::Edit(list_id, _, _)) = form.mode;
            let properties = lists
                .get_by_id(list_id)
                .map(|list| list.get_all_properties())
                .unwrap_or_default();

            layers = layers.push(card_form::view(palette, form, properties));
        }

        let question = self
            .pending_action
            .as_ref()
            .and_then(|action| confirmation_text(lists, action));

        // Hidden while the confirm dialog is open, so there are never two
        // backdrops. Its state stays, so "Cancel" there brings it back.
        if question.is_none()
            && let Some(dialog) = &self.properties_dialog
            && let Some(list) = lists.get_by_id(dialog.list_id)
        {
            layers = layers.push(match &dialog.form {
                Some(form) => property_form::view(palette, form),
                None => properties::view(palette, list),
            });
        }

        // Also hidden while the confirm dialog is open, for the same reason.
        if question.is_none()
            && let Some(form) = &self.sort_form
            && let Some(list) = lists.get_by_id(form.list_id)
        {
            layers = layers.push(sort_form::view(palette, form, list.get_all_properties()));
        }

        // The confirm dialog is above the forms: it asks about an action that
        // cannot be undone, so they may not cover it or take clicks past it.
        if let Some((title, message)) = question {
            layers = layers.push(confirm::view(
                palette,
                title,
                message,
                "Delete",
                true,
                Message::PendingActionConfirmed,
                Message::PendingActionCancelled,
            ));
        }

        // Above the forms and the confirm dialog: the file is read in the
        // background, so the question may arrive while one of them is open.
        if let Some(imported) = &self.pending_import {
            layers = layers.push(import_conflict::view(
                palette,
                &lists.import_conflicts(imported),
                Message::ImportCancelled,
                Message::ImportReplaceChosen,
                Message::ImportKeepBothChosen,
            ));
        }

        // Above the other dialogs: a failed save must not stay hidden.
        if let Some(layer) = self.error_layer() {
            layers = layers.push(layer);
        }

        // The last layer: the window is about to close, so this comes first.
        if let Some(question) = &self.close_question {
            layers = layers.push(unsaved_changes::view(
                palette,
                question.save_failed,
                Message::ClosingCancelled,
                Message::ChangesDiscarded,
                Message::SaveAndCloseRequested,
            ));
        }

        mouse_area(layers).on_move(Message::CursorMoved).into()
    }

    /// The error dialog for the current error, as a layer of the window.
    /// `None` without an error.
    fn error_layer(&self) -> Option<Element<'_, Message>> {
        let palette = self.preferences.theme.palette();

        let open_error = self.current_error.as_ref()?;
        let expanded = open_error.details_expanded;

        match &open_error.error {
            Error::DataFolderUnavailable(storage_error) => Some(error::view(
                palette,
                "Could not open the data folder",
                "Todify cannot open or create the folder for its files. Retry, or quit.",
                Some(error_detail(storage_error)),
                expanded,
                Message::ErrorDetailsToggled,
                startup_error_buttons(),
            )),
            Error::LockedByAnotherInstance(storage_error) => {
                let [quit, retry] = startup_error_buttons();
                let read_only = ("Read-only", Variant::Secondary, Message::ReadOnlyRequested);

                Some(error::view(
                    palette,
                    "Todify is already running",
                    "Another Todify window is using your lists. Close it and retry, open the \
                     lists read-only, or quit.",
                    Some(error_detail(storage_error)),
                    expanded,
                    Message::ErrorDetailsToggled,
                    [quit, read_only, retry],
                ))
            }
            Error::ListsSaveFailed(storage_error) => Some(error::view(
                palette,
                "Could not save lists",
                "Your changes are still here. Retry now, or dismiss and keep working; \
                 the next save will try again.",
                Some(error_detail(storage_error)),
                expanded,
                Message::ErrorDetailsToggled,
                [
                    ("Dismiss", Variant::Secondary, Message::ErrorDismissed),
                    ("Retry", Variant::Primary, Message::ErrorRetryRequested),
                ],
            )),
            // Not in read-only mode: empty lists there could only be looked at.
            Error::ListsLoadFailed(storage_error)
                if self.mode == WorkingMode::Normal && can_work_anyway(storage_error) =>
            {
                let [quit, retry] = startup_error_buttons();
                let work_anyway = ("Work anyway", Variant::Danger, Message::WorkAnywayRequested);

                Some(error::view(
                    palette,
                    "Could not load lists",
                    "The lists file is damaged or has an unsupported format. Retry, quit and \
                     leave the file unchanged, or work anyway with empty lists. The next save \
                     will keep a copy of the file and overwrite it.",
                    Some(error_detail(storage_error)),
                    expanded,
                    Message::ErrorDetailsToggled,
                    [quit, retry, work_anyway],
                ))
            }
            Error::ListsLoadFailed(storage_error) => Some(error::view(
                palette,
                "Could not load lists",
                "The lists file is damaged or cannot be read. Retry, or quit and leave the \
                 file unchanged.",
                Some(error_detail(storage_error)),
                expanded,
                Message::ErrorDetailsToggled,
                startup_error_buttons(),
            )),
            Error::ListsExportFailed(transfer_error) => Some(error::view(
                palette,
                "Could not export lists",
                "Nothing was exported. Check the folder and try again.",
                Some(transfer_error_detail(transfer_error)),
                expanded,
                Message::ErrorDetailsToggled,
                [("Dismiss", Variant::Secondary, Message::ErrorDismissed)],
            )),
            Error::ListsImportFailed(transfer_error) => Some(error::view(
                palette,
                "Could not import lists",
                "Nothing was imported, and your lists have not changed.",
                Some(transfer_error_detail(transfer_error)),
                expanded,
                Message::ErrorDetailsToggled,
                [("Dismiss", Variant::Secondary, Message::ErrorDismissed)],
            )),
        }
    }

    /// Closes the context menu and opens the list name dialog with the
    /// current name of the list, then focuses the field. Does nothing more
    /// when the list does not exist.
    fn request_list_rename(&mut self, list_id: u16) -> Task<Message> {
        self.context_menu = None;

        let Some(list) = self
            .lists
            .as_ref()
            .and_then(|lists| lists.get_by_id(list_id))
        else {
            return Task::none();
        };

        self.list_form = Some(ListForm {
            mode: ListFormMode::Rename(list_id),
            name: list.get_name().to_owned(),
        });

        operation::focus(list_name::LIST_NAME_ID)
    }

    /// Creates or renames the list with the name from the dialog and closes
    /// the dialog. When the name is rejected, the dialog stays open.
    fn submit_list_form(&mut self) {
        let (Some(lists), Some(form)) = (&mut self.lists, &self.list_form) else {
            return;
        };

        let result = match form.mode {
            ListFormMode::Create => lists.add(&form.name).map(|_| ()),
            ListFormMode::Rename(list_id) => lists.rename(list_id, &form.name),
        };

        // On an error the form stays open, so the typed name is not lost.
        if result.is_ok() {
            self.mark_changed();
            self.list_form = None;
        }
    }

    /// Closes the context menu and asks where to export the list, with a file
    /// name from its name. Does nothing more when the list does not exist.
    fn request_list_export(&mut self, list_id: u16) -> Task<Message> {
        self.context_menu = None;

        let Some(lists) = &self.lists else {
            return Task::none();
        };

        let (Some(list), Some(only_this_list)) =
            (lists.get_by_id(list_id), lists.with_only(list_id))
        else {
            return Task::none();
        };

        let file_name = transfer::list_file_name(list.get_name());

        self.export_dialog_task(only_this_list, file_name)
    }

    /// Asks where to export all lists. Does nothing without lists.
    fn request_export_of_all(&mut self) -> Task<Message> {
        let Some(lists) = self
            .lists
            .as_ref()
            .filter(|lists| !lists.get_all().is_empty())
        else {
            return Task::none();
        };

        self.export_dialog_task(lists.clone(), transfer::ALL_LISTS_FILE_NAME.to_owned())
    }

    /// Opens the save dialog with `file_name` suggested and keeps `lists` for
    /// its answer. Does nothing while a file dialog is open.
    fn export_dialog_task(&mut self, lists: ListManager, file_name: String) -> Task<Message> {
        if self.file_dialog.is_some() {
            return Task::none();
        }

        self.file_dialog = Some(FileDialog::Export(lists));

        transfer::save_dialog(file_name).map(Message::ExportPathChosen)
    }

    /// Starts writing the lists that the save dialog was opened for to `path`
    /// in the background. Without a path, so after a cancelled dialog, nothing
    /// is written. An export is no change of the lists and no save of them.
    fn export_task(&mut self, path: Option<PathBuf>) -> Task<Message> {
        // `take` comes first, so a cancelled dialog is forgotten too.
        let (Some(FileDialog::Export(lists)), Some(path)) = (self.file_dialog.take(), path) else {
            return Task::none();
        };

        Task::perform(
            async move { export_lists(&lists, &path).map_err(Arc::new) },
            Message::ListsExported,
        )
    }

    /// Asks which file to import lists from. Does nothing without loaded lists,
    /// while a file dialog is open, or while an earlier import is not finished:
    /// its file is being read or its question is open.
    fn request_import(&mut self) -> Task<Message> {
        if self.lists.is_none()
            || self.file_dialog.is_some()
            || self.import_read_in_progress
            || self.pending_import.is_some()
        {
            return Task::none();
        }

        self.file_dialog = Some(FileDialog::Import);

        transfer::open_dialog().map(Message::ImportPathChosen)
    }

    /// Starts reading the lists from the file at `path` in the background.
    /// Without a path, so after a cancelled dialog, nothing is read.
    fn read_import_task(&mut self, path: Option<PathBuf>) -> Task<Message> {
        // `take` comes first, so a cancelled dialog is forgotten too.
        let (Some(FileDialog::Import), Some(path)) = (self.file_dialog.take(), path) else {
            return Task::none();
        };

        self.import_read_in_progress = true;

        Task::perform(
            async move { read_lists(&path).map_err(Arc::new) },
            Message::ImportRead,
        )
    }

    /// Takes the lists that were read from a file. When one of their names is
    /// already in use, keeps them and so opens the question; otherwise adds
    /// them at once.
    fn receive_imported_lists(&mut self, imported: ImportedLists) {
        let has_conflicts = self
            .lists
            .as_ref()
            .is_some_and(|lists| !lists.import_conflicts(&imported).is_empty());

        if has_conflicts {
            self.pending_import = Some(imported);
        } else {
            // Without a taken name both modes do the same.
            self.merge_imported_lists(imported, ImportMode::KeepBoth);
        }
    }

    /// Closes the question about taken names and merges the waiting lists as
    /// `mode` says. Does nothing without that question.
    fn answer_import_question(&mut self, mode: ImportMode) {
        // `take` empties the field, so a second click merges nothing.
        let Some(imported) = self.pending_import.take() else {
            return;
        };

        // A replaced list keeps its ID but gets other columns and cards, so
        // everything that holds their IDs closes first. It stays closed also
        // when the merge fails.
        if mode == ImportMode::ReplaceSameName {
            self.context_menu = None;
            self.pending_action = None;
            self.close_forms_and_drag();
        }

        self.merge_imported_lists(imported, mode);
    }

    /// Adds the imported lists to the loaded ones as `mode` says and marks a
    /// change. The screen and the selected list stay as they are. When core
    /// rejects the lists, they do not change and the error dialog opens.
    fn merge_imported_lists(&mut self, imported: ImportedLists, mode: ImportMode) {
        let Some(lists) = &mut self.lists else {
            return;
        };

        match lists.import(imported, mode) {
            Ok(()) => self.mark_changed(),
            Err(error) => {
                let failed = Error::ListsImportFailed(Arc::new(error));
                self.current_error = Some(OpenError::new(failed));
            }
        }
    }

    /// Closes the context menu and opens the column name dialog with the
    /// current name of the column, then focuses the field. Does nothing more
    /// when the list or the column does not exist.
    fn request_column_rename(&mut self, list_id: u16, column_id: u8) -> Task<Message> {
        self.context_menu = None;

        let Some(column) = self
            .lists
            .as_ref()
            .and_then(|lists| lists.get_by_id(list_id))
            .and_then(|list| list.get_column_by_id(column_id))
        else {
            return Task::none();
        };

        self.column_form = Some(ColumnForm {
            mode: ColumnFormMode::Rename(list_id, column_id),
            name: column.get_name().to_owned(),
        });

        operation::focus(column_name::COLUMN_NAME_ID)
    }

    /// Creates or renames the column with the name from the dialog and closes
    /// the dialog. When the name is rejected, or the list or the column does
    /// not exist, the dialog stays open.
    fn submit_column_form(&mut self) {
        let (Some(lists), Some(form)) = (&mut self.lists, &self.column_form) else {
            return;
        };

        let (ColumnFormMode::Create(list_id) | ColumnFormMode::Rename(list_id, _)) = form.mode;

        let Some(list) = lists.get_mut_by_id(list_id) else {
            return;
        };

        let result = match form.mode {
            ColumnFormMode::Create(_) => list.add_column(&form.name).map(|_| ()),
            ColumnFormMode::Rename(_, column_id) => list.rename_column(column_id, &form.name),
        };

        // On an error the form stays open, so the typed name is not lost.
        if result.is_ok() {
            self.mark_changed();
            self.column_form = None;
        }
    }

    /// Closes the context menu and opens the card dialog with the current
    /// name, description and property values of the card, then focuses the
    /// name field. Does nothing more when the list, the column or the card does
    /// not exist.
    fn request_card_edit(&mut self, list_id: u16, column_id: u8, card_id: u16) -> Task<Message> {
        self.context_menu = None;

        let Some(list) = self
            .lists
            .as_ref()
            .and_then(|lists| lists.get_by_id(list_id))
        else {
            return Task::none();
        };

        let Some(card) = list.get_card_by_id(column_id, card_id) else {
            return Task::none();
        };

        self.card_form = Some(CardForm {
            mode: CardFormMode::Edit(list_id, column_id, card_id),
            name: card.get_name().to_owned(),
            description: text_editor::Content::with_text(card.get_description()),
            fields: property_fields(list, Some(card)),
        });

        operation::focus(card_form::CARD_NAME_ID)
    }

    /// Creates or edits the card with the texts and the property values from
    /// the dialog and closes the dialog. When a property field or the name is
    /// rejected, or the list, the column or the card does not exist, the dialog
    /// stays open.
    fn submit_card_form(&mut self) {
        let (Some(lists), Some(form)) = (&mut self.lists, &mut self.card_form) else {
            return;
        };

        let (CardFormMode::Create(list_id, _) | CardFormMode::Edit(list_id, _, _)) = form.mode;

        let Some(list) = lists.get_mut_by_id(list_id) else {
            return;
        };

        // Every field is read before anything changes, so a wrong number or
        // date leaves the card as it was, or creates none.
        let mut values = Vec::new();
        let mut rejected = false;

        for property in list.get_all_properties() {
            let Some(field) = form.fields.get_mut(&property.get_id()) else {
                continue;
            };

            match field.value.to_property_value(property.get_kind()) {
                Ok(value) => values.push((property.get_id(), value)),
                // The loop goes on, so every wrong field gets its message.
                Err(error) => {
                    field.error = Some(error);
                    rejected = true;
                }
            }
        }

        if rejected {
            return;
        }

        // The name goes first: when core rejects it, nothing has changed yet.
        let named = match form.mode {
            CardFormMode::Create(_, column_id) => list
                .add_card(column_id, &form.name)
                .map(|card_id| (column_id, card_id)),
            CardFormMode::Edit(_, column_id, card_id) => list
                .rename_card(column_id, card_id, &form.name)
                .map(|()| (column_id, card_id)),
        };

        // On an error the form stays open, so the typed texts are not lost.
        let Ok((column_id, card_id)) = named else {
            return;
        };

        // The card exists from here on. If the description or a value fails, the
        // dialog stays open with its texts, and because it now edits that card,
        // another submit cannot add a second one.
        form.mode = CardFormMode::Edit(list_id, column_id, card_id);

        // Stored as typed, with no trimming: `Content::text` of iced 0.14 puts
        // line endings only between lines. It adds none at the end, and an
        // empty editor gives an empty string, so there is nothing to undo.
        let description = form.description.text();

        let stored = list
            .change_card_description(column_id, card_id, &description)
            .is_ok()
            && values.into_iter().all(|(property_id, value)| {
                list.set_card_value(column_id, card_id, property_id, value)
                    .is_ok()
            });

        if stored {
            self.card_form = None;
        }

        // Also when the rest failed: the name is already stored. At the
        // end, because the method borrows all of `self`, and `list` and `form`
        // borrow parts of it until here.
        self.mark_changed();
    }

    /// The open property dialog, for a change of what it holds, so the error of
    /// the last submit is cleared. `None` when it is closed.
    fn edit_property_form(&mut self) -> Option<&mut PropertyForm> {
        let form = self.properties_dialog.as_mut()?.form.as_mut()?;
        form.error = None;

        Some(form)
    }

    /// Adds an option without a name at the end of the property dialog and
    /// focuses its field. Does nothing when that dialog is closed.
    fn add_property_option(&mut self) -> Task<Message> {
        let Some(form) = self.edit_property_form() else {
            return Task::none();
        };

        form.options.push(OptionDraft {
            id: None,
            name: String::new(),
        });

        operation::focus(property_form::option_name_id(form.options.len() - 1))
    }

    /// Swaps the option at `upper` in the property dialog with the one below it.
    /// Does nothing when one of the two does not exist.
    fn swap_property_options(&mut self, upper: usize) {
        if let Some(form) = self.edit_property_form()
            && upper < form.options.len().saturating_sub(1)
        {
            form.options.swap(upper, upper + 1);
        }
    }

    /// Opens an empty property dialog for a new text property, then focuses the
    /// name field. Does nothing without the Properties dialog.
    fn request_property_creation(&mut self) -> Task<Message> {
        let Some(dialog) = &mut self.properties_dialog else {
            return Task::none();
        };

        dialog.form = Some(PropertyForm {
            mode: PropertyFormMode::Create,
            name: String::new(),
            kind: PropertyKind::Text,
            options: Vec::new(),
            error: None,
        });

        operation::focus(property_form::PROPERTY_NAME_ID)
    }

    /// Opens the property dialog with the current name, type and options of the
    /// property, then focuses the name field. Does nothing without the
    /// Properties dialog, or when its list or the property does not exist.
    fn request_property_edit(&mut self, property_id: u16) -> Task<Message> {
        let (Some(lists), Some(dialog)) = (&self.lists, &mut self.properties_dialog) else {
            return Task::none();
        };

        let Some(property) = lists
            .get_by_id(dialog.list_id)
            .and_then(|list| list.get_property_by_id(property_id))
        else {
            return Task::none();
        };

        dialog.form = Some(PropertyForm {
            mode: PropertyFormMode::Edit(property_id),
            name: property.get_name().to_owned(),
            kind: property.get_kind(),
            options: property
                .get_options()
                .iter()
                .map(|option| OptionDraft {
                    id: Some(option.get_id()),
                    name: option.get_name().to_owned(),
                })
                .collect(),
            error: None,
        });

        operation::focus(property_form::PROPERTY_NAME_ID)
    }

    /// Saves the property dialog, but asks first when that removes options that
    /// cards use.
    fn submit_property_form(&mut self) {
        match self.count_cards_losing_their_option() {
            0 => self.save_property_form(),
            card_count => {
                self.pending_action = Some(PendingAction::DeletePropertyOptions { card_count });
            }
        }
    }

    /// How many cards would lose their value if the property dialog were saved
    /// now: those with an option that no draft names. 0 also when core would
    /// reject the save, which then shows why instead of asking first.
    fn count_cards_losing_their_option(&self) -> usize {
        let (Some(lists), Some(dialog)) = (&self.lists, &self.properties_dialog) else {
            return 0;
        };

        let (Some(form), Some(list)) = (&dialog.form, lists.get_by_id(dialog.list_id)) else {
            return 0;
        };

        // A new property has no values yet.
        let PropertyFormMode::Edit(property_id) = form.mode else {
            return 0;
        };

        let Some(property) = list.get_property_by_id(property_id) else {
            return 0;
        };

        // Core cannot check a change without making it, so a copy takes it.
        if list
            .clone()
            .update_property(property_id, &form.name, &form.options)
            .is_err()
        {
            return 0;
        }

        // No card is counted twice: it has at most one option of a property.
        property
            .get_options()
            .iter()
            .filter(|option| {
                !form
                    .options
                    .iter()
                    .any(|draft| draft.id == Some(option.get_id()))
            })
            .map(|option| list.count_cards_with_option(property_id, option.get_id()))
            .sum()
    }

    /// Creates or changes the property as the property dialog says and goes
    /// back to the Properties dialog. When core rejects it, or the list or the
    /// property does not exist, the property dialog stays open.
    fn save_property_form(&mut self) {
        let (Some(lists), Some(dialog)) = (&mut self.lists, &mut self.properties_dialog) else {
            return;
        };

        let (Some(form), Some(list)) = (&mut dialog.form, lists.get_mut_by_id(dialog.list_id))
        else {
            return;
        };

        // The dialog keeps the drafts when another type is chosen, but core takes
        // options only for a choice.
        let options: &[OptionDraft] = if form.kind == PropertyKind::Choice {
            &form.options
        } else {
            &[]
        };

        let result = match form.mode {
            PropertyFormMode::Create => list
                .add_property(&form.name, form.kind, options)
                .map(|_| ()),
            PropertyFormMode::Edit(property_id) => {
                list.update_property(property_id, &form.name, options)
            }
        };

        match result {
            Ok(()) => {
                dialog.form = None;
                self.mark_changed();
            }
            // The form stays open, so the typed texts are not lost.
            Err(error) => form.error = Some(error),
        }
    }

    /// Opens the sort dialog with the current sorting of the list, or with
    /// "None" and ascending when it has none. Does nothing when the list does
    /// not exist.
    fn request_sort(&mut self, list_id: u16) {
        let Some(list) = self
            .lists
            .as_ref()
            .and_then(|lists| lists.get_by_id(list_id))
        else {
            return;
        };

        let sort = list.get_card_sort();

        self.sort_form = Some(SortForm {
            list_id,
            property_id: sort.map(|sort| sort.property_id),
            direction: sort.map_or(SortDirection::Ascending, |sort| sort.direction),
        });
    }

    /// Closes the sort dialog and saves its choice in the list. The sorting that
    /// the list already has is not a change. When the list does not exist or
    /// core rejects the sorting, nothing changes.
    fn submit_sort_form(&mut self) {
        // `take` closes the dialog, whatever happens next.
        let Some(form) = self.sort_form.take() else {
            return;
        };

        let Some(list) = self
            .lists
            .as_mut()
            .and_then(|lists| lists.get_mut_by_id(form.list_id))
        else {
            return;
        };

        // Without a property there is no sorting, so the direction of "None"
        // never counts as a change.
        let sort = form.property_id.map(|property_id| CardSort {
            property_id,
            direction: form.direction,
        });

        if list.get_card_sort() == sort {
            return;
        }

        if list.set_card_sort(sort).is_ok() {
            self.mark_changed();
        }
    }

    /// Closes the forms and dialogs of the lists and ends a drag, all without
    /// saving anything.
    fn close_forms_and_drag(&mut self) {
        self.list_form = None;
        self.column_form = None;
        self.card_form = None;
        self.properties_dialog = None;
        self.sort_form = None;
        self.drag = None;
    }

    /// Runs the action that the confirm dialog approved and closes the dialog.
    /// Does nothing more when what the action would delete does not exist.
    fn confirm_pending_action(&mut self) {
        // `take` empties the field, so the action cannot run twice.
        let Some(action) = self.pending_action.take() else {
            return;
        };

        let Some(lists) = &mut self.lists else {
            return;
        };

        match action {
            PendingAction::DeleteList(list_id) => {
                if lists.remove(list_id).is_some() {
                    self.mark_changed();

                    if self.selected_list == Some(list_id) {
                        self.selected_list = None;
                    }
                }
            }
            PendingAction::DeleteColumn { list_id, column_id } => {
                // The only error is a missing column, and then there is
                // nothing to delete.
                if let Some(list) = lists.get_mut_by_id(list_id)
                    && list.remove_column(column_id).is_ok()
                {
                    self.mark_changed();
                }
            }
            PendingAction::DeleteCard {
                list_id,
                column_id,
                card_id,
            } => {
                // `None` means a missing column or card, and then there is
                // nothing to delete.
                if let Some(list) = lists.get_mut_by_id(list_id)
                    && list.remove_card(column_id, card_id).is_some()
                {
                    self.mark_changed();
                }
            }
            PendingAction::DeleteProperty {
                list_id,
                property_id,
            } => {
                // The only error is a missing property, and then there is
                // nothing to delete.
                if let Some(list) = lists.get_mut_by_id(list_id)
                    && list.remove_property(property_id).is_ok()
                {
                    self.mark_changed();
                }
            }
            PendingAction::DeletePropertyOptions { .. } => self.save_property_form(),
        }
    }

    /// Starts dragging the column, with its own place as the drop place: the
    /// cursor is already over it, so no hover message comes for it. Does
    /// nothing during another drag, or when the list or the column does not
    /// exist.
    fn start_column_drag(&mut self, list_id: u16, column_id: u8) {
        if self.drag.is_some() {
            return;
        }

        let Some(column) = self
            .lists
            .as_ref()
            .and_then(|lists| lists.get_by_id(list_id))
            .and_then(|list| list.get_column_by_id(column_id))
        else {
            return;
        };

        self.drag = Some(Drag::Column {
            list_id,
            column_id,
            drop_index: Some(column.get_place()),
        });
    }

    /// Starts dragging the card, with its own place as the drop place: the
    /// cursor is already over it, so no hover message comes for it. Does
    /// nothing during another drag, or when the list, the column or the card
    /// does not exist.
    fn start_card_drag(&mut self, list_id: u16, column_id: u8, card_id: u16) {
        if self.drag.is_some() {
            return;
        }

        let Some(card) = self
            .lists
            .as_ref()
            .and_then(|lists| lists.get_by_id(list_id))
            .and_then(|list| list.get_card_by_id(column_id, card_id))
        else {
            return;
        };

        self.drag = Some(Drag::Card {
            list_id,
            column_id,
            card_id,
            target: Some((column_id, card.get_place())),
        });
    }

    /// Takes the hovered place as the drop place of the drag, unless it would
    /// move the item against the cursor. A place is taken when there is none
    /// yet, when it is in another column than the current card target, or when
    /// it follows the last cursor movement. Does nothing without a drag.
    ///
    /// For a card of a sorted list only the hovered column counts, and
    /// [`sorted_drop_place`] gives the place in it: the sort decides where the
    /// card stands, so the cursor cannot.
    fn hover_drop_place(&mut self, column_index: u8, card_target: Option<(u8, u16)>) {
        // Why the direction matters: a dragged item that is shorter than its
        // neighbor swaps places with it, which puts the cursor over the
        // neighbor again, and the neighbor would send the item straight back.
        //
        // Which movement this is: `MouseArea` of iced updates its content
        // first, so on a cursor move the hover arrives ahead of `CursorMoved`
        // from the root area, and this is the previous movement. A hover caused
        // only by the new layout arrives with no new movement, so this is still
        // the movement that led to the swap.
        let movement = self.cursor_movement;

        match &mut self.drag {
            Some(Drag::Column { drop_index, .. }) => {
                if drop_index
                    .is_none_or(|current| follows_cursor(current, column_index, movement.x))
                {
                    *drop_index = Some(column_index);
                }
            }
            Some(Drag::Card {
                list_id,
                column_id,
                card_id,
                target,
            }) => {
                // "Add column" holds no cards, so the last target stays.
                let Some((new_column_id, hovered_place)) = card_target else {
                    return;
                };
                let new_place = self
                    .lists
                    .as_ref()
                    .and_then(|lists| lists.get_by_id(*list_id))
                    .and_then(|list| sorted_drop_place(list, *column_id, *card_id, new_column_id))
                    .unwrap_or(hovered_place);

                if target.is_none_or(|(target_id, place)| {
                    target_id != new_column_id || follows_cursor(place, new_place, movement.y)
                }) {
                    *target = Some((new_column_id, new_place));
                }
            }
            None => {}
        }
    }

    /// Ends the drag and moves the dragged column or card to its drop place.
    /// Without a drag or a drop place, when the drop place is the item's own
    /// place, or when the list, the column or the card no longer exists, nothing
    /// moves.
    fn finish_drag(&mut self) {
        // `take` empties the field, so the drag cannot be finished twice.
        let Some(drag) = self.drag.take() else {
            return;
        };

        let Some(lists) = &mut self.lists else {
            return;
        };

        // On a core error the item stays where it is. That is enough: the
        // indexes come from the view, and the data does not change during a drag.
        let moved = match drag {
            Drag::Column {
                list_id,
                column_id,
                drop_index: Some(drop_index),
            } => {
                let Some(list) = lists.get_mut_by_id(list_id) else {
                    return;
                };

                // A drop on the own place, such as after a plain click, is not
                // a change.
                if list
                    .get_column_by_id(column_id)
                    .is_some_and(|column| column.get_place() == drop_index)
                {
                    return;
                }

                list.move_column_to(column_id, drop_index).is_ok()
            }
            Drag::Card {
                list_id,
                column_id,
                card_id,
                target: Some((target_column_id, target_place)),
            } => {
                let Some(list) = lists.get_mut_by_id(list_id) else {
                    return;
                };

                // A drop on the own place, such as after a plain click, is not
                // a change.
                if column_id == target_column_id
                    && list
                        .get_card_by_id(column_id, card_id)
                        .is_some_and(|card| card.get_place() == target_place)
                {
                    return;
                }

                // The returned card ID is not needed: the GUI does not keep it.
                list.move_card_to_column(column_id, card_id, target_column_id, target_place)
                    .is_ok()
            }
            // No drop place: the cursor is outside the board, so the drag is
            // cancelled.
            Drag::Column {
                drop_index: None, ..
            }
            | Drag::Card { target: None, .. } => false,
        };

        if moved {
            self.mark_changed();
        }
    }

    /// Records a change of the lists and starts the countdown to an autosave
    /// again. Every change of them goes through here, also one that a future
    /// branch adds, so whatever must follow a change has one place. A failed
    /// save is not a change: it sets `dirty` back itself and starts no
    /// countdown.
    fn mark_changed(&mut self) {
        self.dirty = true;
        self.autosave.restart();
    }

    /// Reads the preferences next to `lists.json`, at once and not in the
    /// background. Does nothing without that path. A failure keeps the defaults,
    /// shows a toast and leaves the file as it is.
    fn load_preferences(&mut self) {
        let Some(directory) = self.lists_path.as_deref().and_then(Path::parent) else {
            return;
        };

        match Preferences::load(directory) {
            Ok(preferences) => self.preferences = preferences,
            Err(error) => self
                .warnings
                .push(Warning::PreferencesLoadFailed(Arc::new(error))),
        }
    }

    /// Writes the preferences next to `lists.json`. Does nothing in read-only
    /// mode or without that path. A failure shows a toast, which the next
    /// successful save removes. It runs here and not in the background: the
    /// file is tiny, so no write can overtake a later one or be cut off when
    /// the window closes.
    fn save_preferences(&mut self) {
        if self.mode == WorkingMode::ReadOnly {
            return;
        }

        let Some(directory) = self.lists_path.as_deref().and_then(Path::parent) else {
            return;
        };

        match self.preferences.save(directory) {
            Ok(()) => self.warnings.remove_preferences_save_failure(),
            Err(error) => self
                .warnings
                .push(Warning::PreferencesSaveFailed(Arc::new(error))),
        }
    }

    /// Adds a warning when the data folder could not be synced after a write.
    fn warn_on_failed_sync(&mut self, directory_sync: DirectorySync) {
        if let DirectorySync::Failed(error) = directory_sync {
            self.warnings.push(Warning::DirectorySyncFailed(error));
        }
    }

    /// Starts reading the lists from disk in the background: at startup, on a
    /// retry and when read-only mode starts. In normal mode opens the storage
    /// first when there is none; if that fails, sets the error and starts
    /// nothing. When the load fails, `lists.json` keeps its content; a backup
    /// that loads replaces it, except in read-only mode, which writes nothing.
    fn load_lists_task(&mut self) -> Task<Message> {
        // Without storage: it takes the lock, and read-only mode takes that
        // over only in a refresh, see `Self::refresh_lists_task`.
        if self.mode == WorkingMode::ReadOnly {
            return Task::perform(
                async { LocalStorage::load_lists_read_only().map_err(Arc::new) },
                Message::ListsLoaded,
            );
        }

        let storage_clone = match &self.local_storage {
            Some(storage) => Arc::clone(storage),
            None => match LocalStorage::new() {
                Ok(storage) => {
                    let storage = Arc::new(storage);
                    self.local_storage = Some(Arc::clone(&storage));
                    storage
                }
                Err(error) => {
                    self.current_error = Some(OpenError::new(storage_open_error(error)));
                    return Task::none();
                }
            },
        };

        Task::perform(
            async move { storage_clone.load_lists().map_err(Arc::new) },
            Message::ListsLoaded,
        )
    }

    /// Whether the lists on screen can be read again: only in read-only mode and
    /// only once they are loaded.
    fn can_refresh(&self) -> bool {
        // In normal mode the file is older than unsaved changes, so reading it
        // would drop them. Without lists the first load is still running or has
        // failed, and that load has its own dialog.
        self.mode == WorkingMode::ReadOnly && self.lists.is_some()
    }

    /// Starts trying for the lock and reading the lists from disk again, both in
    /// the background. Does nothing when [`Self::can_refresh`] is false or when
    /// a refresh is already running.
    fn refresh_lists_task(&mut self) -> Task<Message> {
        if !self.can_refresh() || self.refresh_in_progress {
            return Task::none();
        }

        self.refresh_in_progress = true;

        Task::perform(
            async {
                // The lock goes first. A read before it could miss the last save
                // of a window that is closing, and the next save from here would
                // erase that change. A successful try keeps the lock, because a
                // try only to check it could get in the way of a window that is
                // starting. A failed one is no failure of the refresh: the other
                // window usually still runs.
                let storage = LocalStorage::new().ok().map(Arc::new);
                // Not `load_lists`, which writes a loaded backup to `lists.json`.
                let result = LocalStorage::load_lists_read_only().map_err(Arc::new);

                (result, storage)
            },
            |(result, storage)| Message::ListsRefreshed(result, storage),
        )
    }

    /// Ends the refresh. Only a loaded `lists.json` replaces the lists; after a
    /// failure they stay on screen, also when a backup loads, because it is
    /// older than them. A success ends the series of failures. Unlike the first
    /// load, it opens no dialog.
    ///
    /// `storage` is there when the refresh got the lock. A success then ends
    /// read-only mode as a normal start would, also with the startup snapshot of
    /// loaded lists. A failure drops `storage` before this returns, which
    /// releases the lock: the window stays read-only, so no save from it can
    /// overwrite `lists.json` with older lists.
    fn finish_refresh(
        &mut self,
        result: Result<LoadOutcome, Arc<StorageError>>,
        storage: Option<Arc<LocalStorage>>,
    ) -> Task<Message> {
        // Before anything else, so no result can leave refreshing blocked.
        self.refresh_in_progress = false;

        match result {
            Ok(LoadOutcome::Loaded(manager)) => {
                // As after deleting the list in this window.
                if self
                    .selected_list
                    .is_some_and(|list_id| manager.get_by_id(list_id).is_none())
                {
                    self.selected_list = None;
                }
                self.failed_refreshes = 0;

                let Some(storage) = storage else {
                    self.lists = Some(manager);
                    return Task::none();
                };

                let manager_clone = manager.clone();
                self.lists = Some(manager);
                self.leave_read_only(storage);
                // After the mode and the storage, because the snapshot needs
                // both.
                return self.startup_snapshot_task(manager_clone);
            }
            // With no lists on screen, a missing file only means that the
            // other window has not saved anything yet.
            Ok(LoadOutcome::Missing)
                if self
                    .lists
                    .as_ref()
                    .is_some_and(|lists| lists.get_all().is_empty()) =>
            {
                self.failed_refreshes = 0;

                // No snapshot, as after a first load that finds no file.
                if let Some(storage) = storage {
                    self.leave_read_only(storage);
                }
            }
            Ok(LoadOutcome::Missing | LoadOutcome::Recovered { .. }) => {
                self.warn_on_failed_refresh(None);
            }
            Err(error) => self.warn_on_failed_refresh(Some(error)),
        }

        // A `storage` that no arm took is dropped here, with its lock.
        Task::none()
    }

    /// Switches to normal mode with `storage`, which holds the lock. The lists on
    /// screen must be the ones read after that lock was taken. Sets no `dirty`:
    /// they are what is on disk.
    fn leave_read_only(&mut self, storage: Arc<LocalStorage>) {
        self.local_storage = Some(storage);
        self.mode = WorkingMode::Normal;
    }

    /// Counts a failed refresh and adds a warning with `cause` when this is the
    /// failure to tell about, see [`FAILED_REFRESHES_FOR_TOAST`].
    fn warn_on_failed_refresh(&mut self, cause: Option<Arc<StorageError>>) {
        // Saturating: failures can go on for as long as the window is open.
        self.failed_refreshes = self.failed_refreshes.saturating_add(1);

        if self.failed_refreshes == FAILED_REFRESHES_FOR_TOAST {
            self.warnings.push(Warning::ListsRefreshFailed(cause));
        }
    }

    /// Starts writing the startup snapshot of the loaded lists in the
    /// background. Does nothing in read-only mode.
    fn startup_snapshot_task(&self, list_manager: ListManager) -> Task<Message> {
        if self.mode == WorkingMode::ReadOnly {
            return Task::none();
        }

        // In normal mode loaded lists always have storage, so this never skips
        // their snapshot.
        let Some(storage) = &self.local_storage else {
            return Task::none();
        };
        let storage_clone = Arc::clone(storage);

        Task::perform(
            async move {
                storage_clone
                    .save_startup_snapshot(&list_manager)
                    .map_err(Arc::new)
            },
            Message::StartupSnapshotSaved,
        )
    }

    /// Saves as [`Self::save_lists_task`] does and remembers that the user
    /// asked, also when that save is one that was already running. Without a
    /// save, such as in read-only mode or with nothing changed, it remembers
    /// nothing.
    fn requested_save_task(&mut self) -> Task<Message> {
        let task = self.save_lists_task();

        // After the call, which may have just started the save.
        if self.save_in_progress {
            self.save_requested = true;
        }

        task
    }

    /// Starts saving the lists in the background; the only way to
    /// `save_lists`. Does nothing in read-only mode, when the lists are not
    /// loaded, when nothing changed or when a save is already running.
    fn save_lists_task(&mut self) -> Task<Message> {
        // Autosave goes through here too, so this check covers it.
        if self.mode == WorkingMode::ReadOnly {
            return Task::none();
        }

        // Without changes there is nothing to save: it would only overwrite
        // the presave copy with the same data or, after "Work anyway", the
        // unusable file with empty lists.
        if !self.dirty || self.save_in_progress {
            return Task::none();
        }

        // Not loaded: saving could overwrite a file that failed to load.
        let Some(lists) = &self.lists else {
            return Task::none();
        };

        // In normal mode loaded lists always have storage, so this never drops
        // a change. It comes before `dirty` and `save_in_progress` change: a
        // return after them would leave a save marked as running forever.
        let Some(storage) = &self.local_storage else {
            return Task::none();
        };

        let list_manager = lists.clone();
        let storage_clone = Arc::clone(storage);

        // Cleared now, not after the save: a change made while the save runs
        // sets it again, so that change is not lost.
        self.dirty = false;
        // This save takes every change that the countdown was for, also when
        // the user asked for it before the time ran out.
        self.autosave.stop();
        self.save_in_progress = true;

        Task::perform(
            async move { storage_clone.save_lists(&list_manager).map_err(Arc::new) },
            Message::ListsSaved,
        )
    }
}

/// The fields of the card dialog: one for each property of `list`, with the
/// values of `card`. `None` stands for a new card, whose fields are empty.
fn property_fields(list: &List, card: Option<&Card>) -> BTreeMap<u16, PropertyField> {
    list.get_all_properties()
        .into_iter()
        .map(|property| {
            let value = card.and_then(|card| card.get_value(property.get_id()));
            let field = PropertyField {
                value: FieldValue::new(property, value),
                error: None,
            };

            (property.get_id(), field)
        })
        .collect()
}

/// The place that the card `card_id` of the column `column_id`, dragged over
/// the column `target_id`, takes instead of the hovered one in a sorted list.
/// In its own column that is its current place, so the drop changes nothing. In
/// another one it is the end of the manual order, which shows once the sort is
/// off. `None` leaves the hovered place: in a list without a sort, and when the
/// card or the column does not exist.
fn sorted_drop_place(list: &List, column_id: u8, card_id: u16, target_id: u8) -> Option<u16> {
    list.get_card_sort()?;

    if target_id == column_id {
        list.get_card_by_id(column_id, card_id).map(Card::get_place)
    } else {
        let target = list.get_column_by_id(target_id)?;

        u16::try_from(target.get_all_cards().len()).ok()
    }
}

/// Whether going from the place `current` to the place `new` agrees with
/// `movement`, the cursor movement along the axis of those places. No movement
/// on that axis allows both directions: otherwise entering a card from the
/// side, such as from the gap between columns, would never work.
fn follows_cursor<T: Ord>(current: T, new: T, movement: f32) -> bool {
    match new.cmp(&current) {
        Ordering::Greater => movement >= 0.0,
        Ordering::Less => movement <= 0.0,
        Ordering::Equal => true,
    }
}

/// [`Message::DragReleased`] when `event` releases the left mouse button or
/// lifts a finger. The status is ignored: a widget that captures the release,
/// such as a button, must not leave the drag running.
fn release_message(event: Event, _status: event::Status, _window: window::Id) -> Option<Message> {
    matches!(
        event,
        Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left))
            | Event::Touch(touch::Event::FingerLifted { .. })
    )
    .then_some(Message::DragReleased)
}

/// [`Message::AutoRefreshDue`] when `event` gives the window the focus.
fn focus_message(event: Event, _status: event::Status, _window: window::Id) -> Option<Message> {
    matches!(event, Event::Window(window::Event::Focused)).then_some(Message::AutoRefreshDue)
}

/// [`Message::SaveRequested`] when `event` presses Ctrl+S, and
/// [`Message::RefreshRequested`] when it presses Ctrl+R or F5; on macOS Cmd
/// takes the place of Ctrl. A held key counts once. The status is ignored, so
/// the shortcuts also work while a text field has the focus.
fn shortcut_message(event: Event, _status: event::Status, _window: window::Id) -> Option<Message> {
    let Event::Keyboard(keyboard::Event::KeyPressed {
        key,
        physical_key,
        modifiers,
        repeat: false,
        ..
    }) = event
    else {
        return None;
    };

    // F5 only alone, so that combinations such as Alt+F5 stay free.
    if matches!(key, keyboard::Key::Named(keyboard::key::Named::F5)) {
        return modifiers.is_empty().then_some(Message::RefreshRequested);
    }

    // Without Alt: Windows reports AltGr as Ctrl+Alt, and AltGr+S types "ś" on
    // a Polish keyboard.
    if !modifiers.command() || modifiers.alt() || modifiers.shift() {
        return None;
    }

    // By the Latin letter, so it also works with a non-Latin layout.
    match key.to_latin(physical_key)?.to_ascii_lowercase() {
        's' => Some(Message::SaveRequested),
        'r' => Some(Message::RefreshRequested),
        _ => None,
    }
}

/// The buttons of the dialogs for the errors that stop the start.
fn startup_error_buttons() -> [(&'static str, Variant, Message); 2] {
    [
        ("Quit", Variant::Secondary, Message::QuitRequested),
        ("Retry", Variant::Primary, Message::ErrorRetryRequested),
    ]
}

/// Whether the dialog of a load that failed with `error` offers "Work anyway".
/// Every variant is listed, so a new one does not compile without a decision.
fn can_work_anyway(error: &StorageError) -> bool {
    match error {
        StorageError::Deserialization { .. } | StorageError::UnsupportedFormatVersion { .. } => {
            true
        }
        // Not `Io`: the file may be fine and only unreadable for now. A later
        // save would then take it as good, and after two saves of the empty
        // lists it would be gone from `lists.json` and from the presave copy.
        // The others do not mean that the file is damaged.
        StorageError::Io { .. }
        | StorageError::Serialization { .. }
        | StorageError::DataDirectoryNotFound
        | StorageError::LockedByAnotherInstance { .. } => false,
    }
}

/// The error of the dialog for a storage that failed to open with `error`.
fn storage_open_error(error: StorageError) -> Error {
    match error {
        StorageError::LockedByAnotherInstance { .. } => {
            Error::LockedByAnotherInstance(Arc::new(error))
        }
        _ => Error::DataFolderUnavailable(Arc::new(error)),
    }
}

/// The technical detail of `error`, which the error dialog and the toast hide
/// behind "More details".
// Full Release (app/errors): these texts move to the message catalog.
fn error_detail(error: &StorageError) -> String {
    match error {
        StorageError::Io { path, source } => format!("{}: {source}", path.display()),
        StorageError::Serialization { source } => source.to_string(),
        StorageError::Deserialization { path, source } => {
            format!("{}: {source}", path.display())
        }
        StorageError::DataDirectoryNotFound => {
            "The system data folder could not be found.".to_owned()
        }
        StorageError::UnsupportedFormatVersion {
            path,
            version_found,
        } => format!(
            "{}: format version {version_found} is not supported",
            path.display()
        ),
        StorageError::LockedByAnotherInstance { path } => {
            format!("{}: locked by another instance", path.display())
        }
    }
}

/// The technical detail of `error`, a failed move of lists to or from a file,
/// which the error dialog hides behind "More details".
// Full Release (app/errors): these texts move to the message catalog.
fn transfer_error_detail(error: &TransferError) -> String {
    match error {
        TransferError::Storage(storage_error) => error_detail(storage_error),
        TransferError::InsideDataDirectory { path } => format!(
            "{}: an export cannot go into the data folder of Todify",
            path.display()
        ),
        TransferError::NoLists { path } => {
            format!("{}: the file holds no list", path.display())
        }
        TransferError::InconsistentLists { path } => format!(
            "{}: the lists in the file contradict themselves",
            path.display()
        ),
        TransferError::ListIdLimitReached => {
            "There are not enough list IDs left for the imported lists.".to_owned()
        }
    }
}

/// The items of the context menu of the list `list_id`, in display order.
/// Read-only mode changes no list, so only "Export" is left there.
fn list_menu_items(
    list_id: u16,
    mode: WorkingMode,
) -> Vec<(&'static str, context_menu::ItemKind, Message)> {
    let export = (
        "Export",
        context_menu::ItemKind::Normal,
        Message::ExportListRequested(list_id),
    );

    match mode {
        WorkingMode::Normal => vec![
            (
                "Rename",
                context_menu::ItemKind::Normal,
                Message::RenameListRequested(list_id),
            ),
            export,
            (
                "Delete",
                context_menu::ItemKind::Danger,
                Message::DeleteListRequested(list_id),
            ),
        ],
        WorkingMode::ReadOnly => vec![export],
    }
}

/// The title and the message of the confirm dialog for `action`. Each action
/// words its own message, because what is lost with it differs. `None` when
/// what the action would delete does not exist.
fn confirmation_text(
    lists: &ListManager,
    action: &PendingAction,
) -> Option<(&'static str, String)> {
    match *action {
        PendingAction::DeleteList(list_id) => lists.get_by_id(list_id).map(|list| {
            (
                "Delete list?",
                format!(
                    "“{}” and all its cards will be deleted. This cannot be undone.",
                    list.get_name()
                ),
            )
        }),
        PendingAction::DeleteColumn { list_id, column_id } => lists
            .get_by_id(list_id)
            .and_then(|list| list.get_column_by_id(column_id))
            .map(|column| {
                (
                    "Delete column?",
                    format!(
                        "“{}” and all its cards will be deleted. This cannot be undone.",
                        column.get_name()
                    ),
                )
            }),
        PendingAction::DeleteCard {
            list_id,
            column_id,
            card_id,
        } => lists
            .get_by_id(list_id)
            .and_then(|list| list.get_card_by_id(column_id, card_id))
            .map(|card| {
                (
                    "Delete card?",
                    format!(
                        "“{}” will be deleted. This cannot be undone.",
                        card.get_name()
                    ),
                )
            }),
        PendingAction::DeleteProperty {
            list_id,
            property_id,
        } => lists
            .get_by_id(list_id)
            .and_then(|list| list.get_property_by_id(property_id))
            .map(|property| {
                (
                    "Delete property?",
                    format!(
                        "“{}” and its values on all cards will be deleted. This cannot be undone.",
                        property.get_name()
                    ),
                )
            }),
        PendingAction::DeletePropertyOptions { card_count } => {
            let message = if card_count == 1 {
                "1 card uses the deleted options and will lose its value. This cannot be undone."
                    .to_owned()
            } else {
                format!(
                    "{card_count} cards use the deleted options and will lose their value. This \
                     cannot be undone."
                )
            };

            Some(("Delete options?", message))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use iced::keyboard::key::{Code, Physical};
    use iced::keyboard::{Key, Location, Modifiers};
    use std::io;
    use std::path::PathBuf;
    use tempfile::TempDir;

    use crate::widgets::property::{options_error_text, value_error_text};

    /// The message for a press of the key `code` that types `letter`.
    fn press(letter: &str, code: Code, modifiers: Modifiers, repeat: bool) -> Option<Message> {
        press_key(Key::Character(letter.into()), code, modifiers, repeat)
    }

    /// The message for a press of the key `code` that means `key`.
    fn press_key(key: Key, code: Code, modifiers: Modifiers, repeat: bool) -> Option<Message> {
        let event = Event::Keyboard(keyboard::Event::KeyPressed {
            key: key.clone(),
            modified_key: key,
            physical_key: Physical::Code(code),
            location: Location::Standard,
            modifiers,
            text: None,
            repeat,
        });

        shortcut_message(event, event::Status::Ignored, window::Id::unique())
    }

    #[test]
    fn command_s_requests_a_save() {
        for letter in ["s", "S"] {
            let message = press(letter, Code::KeyS, Modifiers::COMMAND, false);

            assert!(matches!(message, Some(Message::SaveRequested)));
        }
    }

    #[test]
    fn other_presses_request_nothing() {
        let command = Modifiers::COMMAND;
        let presses = [
            ("s", Code::KeyS, Modifiers::NONE, false),
            ("s", Code::KeyS, command | Modifiers::ALT, false),
            ("s", Code::KeyS, command | Modifiers::SHIFT, false),
            ("s", Code::KeyS, command, true),
            ("r", Code::KeyR, Modifiers::NONE, false),
            ("r", Code::KeyR, command | Modifiers::ALT, false),
            ("r", Code::KeyR, command | Modifiers::SHIFT, false),
            ("r", Code::KeyR, command, true),
            ("a", Code::KeyA, command, false),
        ];

        for (letter, code, modifiers, repeat) in presses {
            let message = press(letter, code, modifiers, repeat);

            assert!(message.is_none(), "{letter} {modifiers:?} {repeat}");
        }
    }

    #[test]
    fn command_r_requests_a_refresh() {
        for letter in ["r", "R"] {
            let message = press(letter, Code::KeyR, Modifiers::COMMAND, false);

            assert!(matches!(message, Some(Message::RefreshRequested)));
        }
    }

    /// The message for a press of F5.
    fn press_f5(modifiers: Modifiers, repeat: bool) -> Option<Message> {
        let key = Key::Named(keyboard::key::Named::F5);

        press_key(key, Code::F5, modifiers, repeat)
    }

    #[test]
    fn f5_requests_a_refresh() {
        let message = press_f5(Modifiers::NONE, false);

        assert!(matches!(message, Some(Message::RefreshRequested)));
    }

    #[test]
    fn f5_with_a_modifier_or_held_requests_nothing() {
        let presses = [
            (Modifiers::ALT, false),
            (Modifiers::SHIFT, false),
            (Modifiers::CTRL, false),
            (Modifiers::LOGO, false),
            (Modifiers::NONE, true),
        ];

        for (modifiers, repeat) in presses {
            let message = press_f5(modifiers, repeat);

            assert!(message.is_none(), "{modifiers:?} {repeat}");
        }
    }

    /// A parser error for the variants that hold one.
    fn parser_error() -> serde_json::Error {
        serde_json::from_str::<serde_json::Value>("Invalid JSON").unwrap_err()
    }

    #[test]
    fn a_damaged_or_unsupported_file_allows_working_anyway() {
        let errors = [
            StorageError::Deserialization {
                path: PathBuf::from("lists.json"),
                source: parser_error(),
            },
            StorageError::UnsupportedFormatVersion {
                path: PathBuf::from("lists.json"),
                version_found: 7,
            },
        ];

        for error in errors {
            assert!(can_work_anyway(&error), "{error:?}");
        }
    }

    #[test]
    fn other_errors_do_not_allow_working_anyway() {
        let errors = [
            StorageError::Io {
                path: PathBuf::from("lists.json"),
                source: io::Error::other("Permission denied"),
            },
            StorageError::Serialization {
                source: parser_error(),
            },
            StorageError::DataDirectoryNotFound,
            StorageError::LockedByAnotherInstance {
                path: PathBuf::from("todify.lock"),
            },
        ];

        for error in errors {
            assert!(!can_work_anyway(&error), "{error:?}");
        }
    }

    #[test]
    fn a_held_lock_has_its_own_error() {
        let error = StorageError::LockedByAnotherInstance {
            path: PathBuf::from("todify.lock"),
        };

        let opened = storage_open_error(error);

        assert!(matches!(opened, Error::LockedByAnotherInstance(_)));
    }

    #[test]
    fn other_open_errors_mean_an_unavailable_data_folder() {
        let errors = [
            StorageError::Io {
                path: PathBuf::from("todify.lock"),
                source: io::Error::other("Permission denied"),
            },
            StorageError::DataDirectoryNotFound,
        ];

        for error in errors {
            // Formatted first, because `storage_open_error` takes the error.
            let case = format!("{error:?}");
            let opened = storage_open_error(error);

            assert!(matches!(opened, Error::DataFolderUnavailable(_)), "{case}");
        }
    }

    #[test]
    fn a_new_error_starts_with_hidden_details() {
        let error = Error::DataFolderUnavailable(Arc::new(StorageError::DataDirectoryNotFound));

        assert!(!OpenError::new(error).details_expanded);
    }

    #[test]
    fn io_error_detail_has_the_path_and_the_system_message() {
        let error = StorageError::Io {
            path: PathBuf::from("lists.json"),
            source: io::Error::other("Permission denied"),
        };

        assert_eq!(error_detail(&error), "lists.json: Permission denied");
    }

    #[test]
    fn deserialization_error_detail_has_the_path_and_the_parser_message() {
        let source = serde_json::from_str::<serde_json::Value>("Invalid JSON").unwrap_err();
        let expected = format!("lists.json: {source}");
        let error = StorageError::Deserialization {
            path: PathBuf::from("lists.json"),
            source,
        };

        assert_eq!(error_detail(&error), expected);
    }

    #[test]
    fn missing_data_directory_detail_says_so() {
        assert_eq!(
            error_detail(&StorageError::DataDirectoryNotFound),
            "The system data folder could not be found."
        );
    }

    #[test]
    fn unsupported_version_detail_has_the_path_and_the_version() {
        let error = StorageError::UnsupportedFormatVersion {
            path: PathBuf::from("lists.json"),
            version_found: 7,
        };

        assert_eq!(
            error_detail(&error),
            "lists.json: format version 7 is not supported"
        );
    }

    #[test]
    fn locked_storage_detail_has_the_path_and_says_it_is_locked() {
        let error = StorageError::LockedByAnotherInstance {
            path: PathBuf::from("todify.lock"),
        };

        assert_eq!(
            error_detail(&error),
            "todify.lock: locked by another instance"
        );
    }

    /// An app in `mode` with one list that has one column with one card, and
    /// the IDs of the three.
    fn app_with_a_card(mode: WorkingMode) -> (App, u16, u8, u16) {
        let mut lists = ListManager::new();
        let list_id = lists.add("List").unwrap();
        let list = lists.get_mut_by_id(list_id).unwrap();
        let column_id = list.add_column("Column").unwrap();
        let card_id = list.add_card(column_id, "Card").unwrap();

        let mut app = App::initial();
        app.mode = mode;
        app.lists = Some(lists);

        (app, list_id, column_id, card_id)
    }

    #[test]
    fn submitting_the_list_form_marks_a_change() {
        let (mut app, ..) = app_with_a_card(WorkingMode::Normal);
        let _ = app.update(Message::CreateListRequested);
        let _ = app.update(Message::ListNameChanged("New".to_owned()));

        let _ = app.update(Message::ListFormSubmitted);

        assert!(app.dirty);
    }

    #[test]
    fn submitting_the_column_form_marks_a_change() {
        let (mut app, list_id, ..) = app_with_a_card(WorkingMode::Normal);
        let _ = app.update(Message::CreateColumnRequested(list_id));
        let _ = app.update(Message::ColumnNameChanged("New".to_owned()));

        let _ = app.update(Message::ColumnFormSubmitted);

        assert!(app.dirty);
    }

    #[test]
    fn submitting_the_card_form_marks_a_change() {
        let (mut app, list_id, column_id, _) = app_with_a_card(WorkingMode::Normal);
        let _ = app.update(Message::CreateCardRequested(list_id, column_id));
        let _ = app.update(Message::CardNameChanged("New".to_owned()));

        let _ = app.update(Message::CardFormSubmitted);

        assert!(app.dirty);
    }

    #[test]
    fn a_rejected_empty_name_marks_no_change() {
        let (mut app, list_id, column_id, _) = app_with_a_card(WorkingMode::Normal);

        // The name of a new item is empty until the user types one.
        let _ = app.update(Message::CreateListRequested);
        let _ = app.update(Message::ListFormSubmitted);
        let _ = app.update(Message::CreateColumnRequested(list_id));
        let _ = app.update(Message::ColumnFormSubmitted);
        let _ = app.update(Message::CreateCardRequested(list_id, column_id));
        let _ = app.update(Message::CardFormSubmitted);

        // The forms stay open, so all three were submitted and rejected.
        assert!(app.list_form.is_some());
        assert!(app.column_form.is_some());
        assert!(app.card_form.is_some());
        assert!(!app.dirty);
    }

    #[test]
    fn every_confirmed_deletion_marks_a_change() {
        let (_, list_id, column_id, card_id) = app_with_a_card(WorkingMode::Normal);
        let requests = [
            Message::DeleteListRequested(list_id),
            Message::DeleteColumnRequested(list_id, column_id),
            Message::DeleteCardRequested(list_id, column_id, card_id),
        ];

        for request in requests {
            let case = format!("{request:?}");
            let (mut app, ..) = app_with_a_card(WorkingMode::Normal);
            let _ = app.update(request);

            let _ = app.update(Message::PendingActionConfirmed);

            assert!(app.dirty, "{case}");
        }
    }

    /// An app in normal mode with the Properties dialog of the list of
    /// [`app_with_a_card`], and the ID of that list.
    fn app_with_the_properties_dialog() -> (App, u16) {
        let (mut app, list_id, ..) = app_with_a_card(WorkingMode::Normal);
        let _ = app.update(Message::PropertiesRequested(list_id));

        (app, list_id)
    }

    /// As [`app_with_the_properties_dialog`], with one number property named
    /// `Estimate` in the list and no change to save, and the ID of the property.
    fn app_with_a_property() -> (App, u16, u16) {
        let (mut app, list_id) = app_with_the_properties_dialog();
        let lists = app.lists.as_mut().unwrap();
        let list = lists.get_mut_by_id(list_id).unwrap();
        let property_id = list
            .add_property("Estimate", PropertyKind::Number, &[])
            .unwrap();

        (app, list_id, property_id)
    }

    /// The names and types of the properties of the list `list_id` in `app`.
    fn properties_of_list(app: &App, list_id: u16) -> Vec<(&str, PropertyKind)> {
        let list = app.lists.as_ref().unwrap().get_by_id(list_id).unwrap();

        list.get_all_properties()
            .into_iter()
            .map(|property| (property.get_name(), property.get_kind()))
            .collect()
    }

    /// Whether `app` shows the property dialog.
    fn has_property_form(app: &App) -> bool {
        app.properties_dialog
            .as_ref()
            .is_some_and(|dialog| dialog.form.is_some())
    }

    #[test]
    fn creating_a_checkbox_property_saves_its_type() {
        let (mut app, list_id) = app_with_the_properties_dialog();
        let _ = app.update(Message::CreatePropertyRequested);
        let _ = app.update(Message::PropertyNameChanged("Paid".to_owned()));
        let _ = app.update(Message::PropertyKindSelected(PropertyKind::Bool));

        let _ = app.update(Message::PropertyFormSubmitted);

        assert_eq!(
            properties_of_list(&app, list_id),
            vec![("Paid", PropertyKind::Bool)]
        );
        assert!(!has_property_form(&app));
        assert!(app.dirty);
    }

    #[test]
    fn creating_a_property_marks_a_change() {
        let (mut app, list_id) = app_with_the_properties_dialog();
        let _ = app.update(Message::CreatePropertyRequested);
        let _ = app.update(Message::PropertyNameChanged("Deadline".to_owned()));
        let _ = app.update(Message::PropertyKindSelected(PropertyKind::Date));

        let _ = app.update(Message::PropertyFormSubmitted);

        assert_eq!(
            properties_of_list(&app, list_id),
            vec![("Deadline", PropertyKind::Date)]
        );
        assert!(app.properties_dialog.is_some());
        assert!(!has_property_form(&app));
        assert!(app.dirty);
    }

    #[test]
    fn renaming_a_property_marks_a_change() {
        let (mut app, list_id, property_id) = app_with_a_property();
        let _ = app.update(Message::EditPropertyRequested(property_id));
        let _ = app.update(Message::PropertyNameChanged("Effort".to_owned()));

        let _ = app.update(Message::PropertyFormSubmitted);

        assert_eq!(
            properties_of_list(&app, list_id),
            vec![("Effort", PropertyKind::Number)]
        );
        assert!(!has_property_form(&app));
        assert!(app.dirty);
    }

    #[test]
    fn a_confirmed_property_deletion_marks_a_change() {
        let (mut app, list_id, property_id) = app_with_a_property();
        let _ = app.update(Message::DeletePropertyRequested(property_id));

        let _ = app.update(Message::PendingActionConfirmed);

        assert!(properties_of_list(&app, list_id).is_empty());
        assert!(app.properties_dialog.is_some());
        assert!(app.dirty);
    }

    #[test]
    fn a_rejected_property_name_keeps_the_form_open() {
        let (mut app, list_id) = app_with_the_properties_dialog();
        let _ = app.update(Message::CreatePropertyRequested);

        let _ = app.update(Message::PropertyFormSubmitted);

        assert!(has_property_form(&app));
        assert!(properties_of_list(&app, list_id).is_empty());
        assert!(!app.dirty);
    }

    #[test]
    fn cancelling_changes_no_property() {
        let (mut app, list_id, property_id) = app_with_a_property();

        let _ = app.update(Message::EditPropertyRequested(property_id));
        let _ = app.update(Message::PropertyNameChanged("Effort".to_owned()));
        let _ = app.update(Message::PropertyFormCancelled);
        let _ = app.update(Message::DeletePropertyRequested(property_id));
        let _ = app.update(Message::PendingActionCancelled);

        assert_eq!(
            properties_of_list(&app, list_id),
            vec![("Estimate", PropertyKind::Number)]
        );
        assert!(app.properties_dialog.is_some());
        assert!(!has_property_form(&app));
        assert!(!app.dirty);
    }

    #[test]
    fn leaving_the_list_closes_the_properties_dialog() {
        let (_, list_id) = app_with_the_properties_dialog();
        let messages = [
            Message::HomeOpened,
            Message::SettingsOpened,
            Message::ListSelected(list_id),
        ];

        for message in messages {
            let case = format!("{message:?}");
            let (mut app, _) = app_with_the_properties_dialog();

            let _ = app.update(message);

            assert!(app.properties_dialog.is_none(), "{case}");
        }
    }

    /// The sorting of the list `list_id` in `app`.
    fn card_sort_of_list(app: &App, list_id: u16) -> Option<CardSort> {
        let list = app.lists.as_ref().unwrap().get_by_id(list_id).unwrap();

        list.get_card_sort()
    }

    /// The property and the direction that the open sort dialog of `app` shows.
    fn sort_choice(app: &App) -> (Option<u16>, SortDirection) {
        let form = app.sort_form.as_ref().unwrap();

        (form.property_id, form.direction)
    }

    /// Sorts the list `list_id` of `app` through the dialog.
    fn apply_sort(app: &mut App, list_id: u16, property_id: u16, direction: SortDirection) {
        let _ = app.update(Message::SortRequested(list_id));
        let _ = app.update(Message::SortPropertySelected(Some(property_id)));
        let _ = app.update(Message::SortDirectionSelected(direction));
        let _ = app.update(Message::SortFormSubmitted);
    }

    /// As [`app_with_a_property`], with the list sorted by it in descending
    /// order and no change to save.
    fn app_with_a_sorted_list() -> (App, u16, u16) {
        let (mut app, list_id, property_id) = app_with_a_property();
        apply_sort(&mut app, list_id, property_id, SortDirection::Descending);
        app.dirty = false;

        (app, list_id, property_id)
    }

    #[test]
    fn applying_a_sort_saves_it_in_the_list_and_marks_a_change() {
        let (mut app, list_id, property_id) = app_with_a_property();

        apply_sort(&mut app, list_id, property_id, SortDirection::Descending);

        assert_eq!(
            card_sort_of_list(&app, list_id),
            Some(CardSort {
                property_id,
                direction: SortDirection::Descending,
            })
        );
        assert!(app.sort_form.is_none());
        assert!(app.dirty);
    }

    #[test]
    fn applying_none_removes_the_sort_and_marks_a_change() {
        let (mut app, list_id, _) = app_with_a_sorted_list();
        let _ = app.update(Message::SortRequested(list_id));
        let _ = app.update(Message::SortPropertySelected(None));

        let _ = app.update(Message::SortFormSubmitted);

        assert_eq!(card_sort_of_list(&app, list_id), None);
        assert!(app.sort_form.is_none());
        assert!(app.dirty);
    }

    #[test]
    fn applying_the_same_choice_marks_no_change() {
        let (mut sorted, sorted_id, _) = app_with_a_sorted_list();
        let (mut unsorted, unsorted_id, _) = app_with_a_property();
        let _ = sorted.update(Message::SortRequested(sorted_id));
        let _ = unsorted.update(Message::SortRequested(unsorted_id));
        // The direction of "None" is not a part of any sorting.
        let _ = unsorted.update(Message::SortDirectionSelected(SortDirection::Descending));

        for mut app in [sorted, unsorted] {
            let _ = app.update(Message::SortFormSubmitted);

            assert!(app.sort_form.is_none());
            assert!(!app.dirty);
        }
    }

    #[test]
    fn applying_a_missing_property_changes_nothing() {
        let (mut app, list_id, property_id) = app_with_a_property();
        let before = card_sort_of_list(&app, list_id);

        apply_sort(&mut app, list_id, property_id + 1, SortDirection::Ascending);

        assert_eq!(card_sort_of_list(&app, list_id), before);
        assert!(!app.dirty);
    }

    #[test]
    fn cancelling_the_sort_dialog_changes_nothing() {
        let (mut app, list_id, property_id) = app_with_a_property();
        let _ = app.update(Message::SortRequested(list_id));
        let _ = app.update(Message::SortPropertySelected(Some(property_id)));

        let _ = app.update(Message::SortFormCancelled);

        assert_eq!(card_sort_of_list(&app, list_id), None);
        assert!(app.sort_form.is_none());
        assert!(!app.dirty);
    }

    #[test]
    fn the_sort_dialog_opens_with_the_current_choice() {
        let (mut unsorted, unsorted_id, _) = app_with_a_property();
        let (mut sorted, sorted_id, property_id) = app_with_a_sorted_list();

        let _ = unsorted.update(Message::SortRequested(unsorted_id));
        let _ = sorted.update(Message::SortRequested(sorted_id));

        assert_eq!(sort_choice(&unsorted), (None, SortDirection::Ascending));
        assert_eq!(
            sort_choice(&sorted),
            (Some(property_id), SortDirection::Descending)
        );
    }

    #[test]
    fn a_missing_list_opens_no_sort_dialog() {
        let (mut app, list_id, _) = app_with_a_property();

        let _ = app.update(Message::SortRequested(list_id + 1));

        assert!(app.sort_form.is_none());
    }

    #[test]
    fn leaving_the_list_closes_the_sort_dialog() {
        let (_, list_id, _) = app_with_a_property();
        let messages = [
            Message::HomeOpened,
            Message::SettingsOpened,
            Message::ListSelected(list_id),
        ];

        for message in messages {
            let case = format!("{message:?}");
            let (mut app, list_id, _) = app_with_a_property();
            let _ = app.update(Message::SortRequested(list_id));

            let _ = app.update(message);

            assert!(app.sort_form.is_none(), "{case}");
        }
    }

    #[test]
    fn read_only_opens_no_sort_dialog() {
        let (mut app, list_id, ..) = app_with_a_card(WorkingMode::ReadOnly);

        let _ = app.update(Message::SortRequested(list_id));

        assert!(app.sort_form.is_none());
    }

    #[test]
    fn read_only_opens_no_properties_dialog() {
        let (mut app, list_id, ..) = app_with_a_card(WorkingMode::ReadOnly);

        let _ = app.update(Message::PropertiesRequested(list_id));

        assert!(app.properties_dialog.is_none());
    }

    /// An app with a choice property `Status` with the options `Open` (ID 0)
    /// and `Done` (ID 1), the card of [`app_with_a_card`] on `Done`, the
    /// property dialog open for it and no change to save. Also returns the IDs
    /// of the list and of the property.
    fn app_editing_a_choice() -> (App, u16, u16) {
        let (mut app, list_id, column_id, card_id) = app_with_a_card(WorkingMode::Normal);
        let lists = app.lists.as_mut().unwrap();
        let list = lists.get_mut_by_id(list_id).unwrap();
        let options = ["Open", "Done"].map(|name| OptionDraft {
            id: None,
            name: name.to_owned(),
        });
        let property_id = list
            .add_property("Status", PropertyKind::Choice, &options)
            .unwrap();
        list.set_card_value(
            column_id,
            card_id,
            property_id,
            Some(PropertyValue::Choice(1)),
        )
        .unwrap();
        let _ = app.update(Message::PropertiesRequested(list_id));
        let _ = app.update(Message::EditPropertyRequested(property_id));

        (app, list_id, property_id)
    }

    /// The value of the property on the only card of the list `list_id`.
    fn value_of_the_card(app: &App, list_id: u16, property_id: u16) -> Option<&PropertyValue> {
        let list = app.lists.as_ref().unwrap().get_by_id(list_id).unwrap();

        list.get_all_columns()[0].get_all_cards()[0].get_value(property_id)
    }

    /// The IDs and names of the saved options of the property.
    fn options_of_property(app: &App, list_id: u16, property_id: u16) -> Vec<(u16, &str)> {
        let list = app.lists.as_ref().unwrap().get_by_id(list_id).unwrap();

        list.get_property_by_id(property_id)
            .unwrap()
            .get_options()
            .iter()
            .map(|option| (option.get_id(), option.get_name()))
            .collect()
    }

    /// The open property dialog of `app`.
    fn property_form(app: &App) -> &PropertyForm {
        app.properties_dialog
            .as_ref()
            .and_then(|dialog| dialog.form.as_ref())
            .unwrap()
    }

    /// The IDs and names of the options in the open property dialog.
    fn drafts(app: &App) -> Vec<(Option<u16>, &str)> {
        property_form(app)
            .options
            .iter()
            .map(|draft| (draft.id, draft.name.as_str()))
            .collect()
    }

    #[test]
    fn creating_a_choice_property_saves_its_options() {
        let (mut app, list_id) = app_with_the_properties_dialog();
        let _ = app.update(Message::CreatePropertyRequested);
        let _ = app.update(Message::PropertyNameChanged("Status".to_owned()));
        let _ = app.update(Message::PropertyKindSelected(PropertyKind::Choice));
        for (index, name) in ["Open", "Done"].into_iter().enumerate() {
            let _ = app.update(Message::PropertyOptionAdded);
            let _ = app.update(Message::PropertyOptionNameChanged(index, name.to_owned()));
        }

        let _ = app.update(Message::PropertyFormSubmitted);

        assert!(!has_property_form(&app));
        assert_eq!(
            options_of_property(&app, list_id, 0),
            vec![(0, "Open"), (1, "Done")]
        );
        assert!(app.dirty);
    }

    #[test]
    fn options_are_left_out_for_another_type() {
        let (mut app, list_id) = app_with_the_properties_dialog();
        let _ = app.update(Message::CreatePropertyRequested);
        let _ = app.update(Message::PropertyNameChanged("Notes".to_owned()));
        let _ = app.update(Message::PropertyKindSelected(PropertyKind::Choice));
        let _ = app.update(Message::PropertyOptionAdded);
        let _ = app.update(Message::PropertyKindSelected(PropertyKind::Text));

        let _ = app.update(Message::PropertyFormSubmitted);

        assert_eq!(
            properties_of_list(&app, list_id),
            vec![("Notes", PropertyKind::Text)]
        );
        assert!(options_of_property(&app, list_id, 0).is_empty());
    }

    #[test]
    fn adding_an_option_focuses_its_field() {
        let (mut app, ..) = app_editing_a_choice();

        let task = app.update(Message::PropertyOptionAdded);

        assert_eq!(task.units(), 1);
        assert_eq!(
            drafts(&app),
            vec![(Some(0), "Open"), (Some(1), "Done"), (None, "")]
        );
    }

    #[test]
    fn an_option_moves_up_and_down() {
        let (mut app, ..) = app_editing_a_choice();

        let _ = app.update(Message::PropertyOptionMovedUp(1));
        assert_eq!(drafts(&app), vec![(Some(1), "Done"), (Some(0), "Open")]);

        let _ = app.update(Message::PropertyOptionMovedDown(0));
        assert_eq!(drafts(&app), vec![(Some(0), "Open"), (Some(1), "Done")]);
    }

    #[test]
    fn a_position_past_the_options_changes_none_of_them() {
        let messages = [
            Message::PropertyOptionMovedUp(0),
            Message::PropertyOptionMovedDown(1),
            Message::PropertyOptionMovedUp(9),
            Message::PropertyOptionMovedDown(usize::MAX),
            Message::PropertyOptionNameChanged(2, "New".to_owned()),
            Message::PropertyOptionRemoved(2),
        ];

        for message in messages {
            let case = format!("{message:?}");
            let (mut app, ..) = app_editing_a_choice();

            let _ = app.update(message);

            assert_eq!(
                drafts(&app),
                vec![(Some(0), "Open"), (Some(1), "Done")],
                "{case}"
            );
        }
    }

    #[test]
    fn renaming_and_reordering_options_keeps_the_card_value() {
        let (mut app, list_id, property_id) = app_editing_a_choice();
        let _ = app.update(Message::PropertyOptionNameChanged(1, "Closed".to_owned()));
        let _ = app.update(Message::PropertyOptionMovedUp(1));

        let _ = app.update(Message::PropertyFormSubmitted);

        assert!(app.pending_action.is_none());
        assert_eq!(
            options_of_property(&app, list_id, property_id),
            vec![(1, "Closed"), (0, "Open")]
        );
        assert_eq!(
            value_of_the_card(&app, list_id, property_id),
            Some(&PropertyValue::Choice(1))
        );
        assert!(app.dirty);
    }

    #[test]
    fn removing_an_unused_option_asks_nothing() {
        let (mut app, list_id, property_id) = app_editing_a_choice();
        let _ = app.update(Message::PropertyOptionRemoved(0));

        let _ = app.update(Message::PropertyFormSubmitted);

        assert!(app.pending_action.is_none());
        assert!(!has_property_form(&app));
        assert_eq!(
            options_of_property(&app, list_id, property_id),
            vec![(1, "Done")]
        );
        assert_eq!(
            value_of_the_card(&app, list_id, property_id),
            Some(&PropertyValue::Choice(1))
        );
    }

    #[test]
    fn removing_a_used_option_asks_before_saving() {
        let (mut app, list_id, property_id) = app_editing_a_choice();
        let _ = app.update(Message::PropertyOptionRemoved(1));

        let _ = app.update(Message::PropertyFormSubmitted);

        assert!(matches!(
            app.pending_action,
            Some(PendingAction::DeletePropertyOptions { card_count: 1 })
        ));
        assert_eq!(options_of_property(&app, list_id, property_id).len(), 2);
        assert!(!app.dirty);

        let _ = app.update(Message::PendingActionConfirmed);

        assert!(!has_property_form(&app));
        assert_eq!(
            options_of_property(&app, list_id, property_id),
            vec![(0, "Open")]
        );
        assert_eq!(value_of_the_card(&app, list_id, property_id), None);
        assert!(app.dirty);
    }

    #[test]
    fn cancelling_that_question_keeps_the_draft_and_the_values() {
        let (mut app, list_id, property_id) = app_editing_a_choice();
        let _ = app.update(Message::PropertyOptionRemoved(1));
        let _ = app.update(Message::PropertyFormSubmitted);

        let _ = app.update(Message::PendingActionCancelled);

        assert!(app.pending_action.is_none());
        assert_eq!(drafts(&app), vec![(Some(0), "Open")]);
        assert_eq!(options_of_property(&app, list_id, property_id).len(), 2);
        assert_eq!(
            value_of_the_card(&app, list_id, property_id),
            Some(&PropertyValue::Choice(1))
        );
        assert!(!app.dirty);
    }

    #[test]
    fn the_question_about_options_counts_the_cards() {
        let lists = ListManager::new();
        let cases = [
            (
                1,
                "1 card uses the deleted options and will lose its value. This cannot be undone.",
            ),
            (
                3,
                "3 cards use the deleted options and will lose their value. This cannot be undone.",
            ),
        ];

        for (card_count, message) in cases {
            let action = PendingAction::DeletePropertyOptions { card_count };

            assert_eq!(
                confirmation_text(&lists, &action),
                Some(("Delete options?", message.to_owned()))
            );
        }
    }

    #[test]
    fn a_rejected_choice_says_why_until_the_next_change() {
        let (mut app, list_id, property_id) = app_editing_a_choice();
        // Also without the option that the card uses: nothing to ask about.
        let _ = app.update(Message::PropertyOptionRemoved(1));
        let _ = app.update(Message::PropertyOptionRemoved(0));

        let _ = app.update(Message::PropertyFormSubmitted);

        assert!(app.pending_action.is_none());
        assert_eq!(
            property_form(&app)
                .error
                .as_ref()
                .and_then(options_error_text),
            Some("Add at least one option")
        );

        let _ = app.update(Message::PropertyOptionAdded);
        assert!(property_form(&app).error.is_none());

        let _ = app.update(Message::PropertyFormSubmitted);
        assert_eq!(
            property_form(&app)
                .error
                .as_ref()
                .and_then(options_error_text),
            Some("Every option needs a name")
        );

        let _ = app.update(Message::PropertyOptionNameChanged(0, "New".to_owned()));
        assert!(property_form(&app).error.is_none());
        assert_eq!(options_of_property(&app, list_id, property_id).len(), 2);
        assert!(!app.dirty);
    }

    #[test]
    fn a_chosen_theme_becomes_the_theme() {
        let mut app = App::initial();

        for theme in ThemeId::ALL {
            let _ = app.update(Message::ThemeSelected(theme));

            assert_eq!(app.preferences.theme, theme);
        }
    }

    /// An app whose `lists.json` would be in `directory`, so it saves the
    /// preferences there.
    fn app_with_preferences_in(directory: &TempDir) -> App {
        let mut app = App::initial();
        app.lists_path = Some(directory.path().join("lists.json"));

        app
    }

    /// The content of `preferences.json` in `directory`.
    fn saved_preferences(directory: &TempDir) -> String {
        std::fs::read_to_string(directory.path().join("preferences.json")).unwrap()
    }

    #[test]
    fn a_chosen_theme_is_saved_next_to_the_lists() {
        let directory = TempDir::new().unwrap();
        let mut app = app_with_preferences_in(&directory);

        let _ = app.update(Message::ThemeSelected(ThemeId::Light));

        assert_eq!(saved_preferences(&directory), r#"{"theme":"light"}"#);
        assert!(app.warnings.current().is_none());
    }

    #[test]
    fn read_only_changes_the_theme_and_saves_nothing() {
        let directory = TempDir::new().unwrap();
        let mut app = app_with_preferences_in(&directory);
        app.mode = WorkingMode::ReadOnly;

        let _ = app.update(Message::ThemeSelected(ThemeId::Light));

        assert_eq!(app.preferences.theme, ThemeId::Light);
        assert_eq!(std::fs::read_dir(directory.path()).unwrap().count(), 0);
    }

    #[test]
    fn a_failed_save_of_the_theme_warns_until_it_is_chosen_again() {
        let directory = TempDir::new().unwrap();
        let mut app = app_with_preferences_in(&directory);
        // A file cannot be renamed over a directory.
        let blocker = directory.path().join("preferences.json");
        std::fs::create_dir(&blocker).unwrap();

        let _ = app.update(Message::ThemeSelected(ThemeId::Light));

        assert_eq!(app.preferences.theme, ThemeId::Light);
        assert!(matches!(
            app.warnings.current(),
            Some(Warning::PreferencesSaveFailed(_))
        ));

        std::fs::remove_dir(&blocker).unwrap();
        let _ = app.update(Message::ThemeSelected(ThemeId::Light));

        assert_eq!(saved_preferences(&directory), r#"{"theme":"light"}"#);
        assert!(app.warnings.current().is_none());
    }

    #[test]
    fn the_saved_theme_is_loaded() {
        let directory = TempDir::new().unwrap();
        let mut saving = app_with_preferences_in(&directory);
        let _ = saving.update(Message::ThemeSelected(ThemeId::Graphite));
        let mut app = app_with_preferences_in(&directory);

        app.load_preferences();

        assert_eq!(app.preferences.theme, ThemeId::Graphite);
        assert!(app.warnings.current().is_none());
    }

    #[test]
    fn a_damaged_preferences_file_warns_and_keeps_the_default_theme() {
        let directory = TempDir::new().unwrap();
        std::fs::write(directory.path().join("preferences.json"), "abc").unwrap();
        let mut app = app_with_preferences_in(&directory);

        app.load_preferences();

        assert_eq!(app.preferences.theme, ThemeId::default());
        assert!(matches!(
            app.warnings.current(),
            Some(Warning::PreferencesLoadFailed(_))
        ));
        assert_eq!(saved_preferences(&directory), "abc");
    }

    #[test]
    fn the_time_of_a_toast_starts_once_the_lists_are_loaded() {
        let mut app = App::initial();
        let units = app.subscription().units();
        app.warnings.push(Warning::ListsRecovered(None));
        assert_eq!(app.subscription().units(), units);

        app.lists = Some(ListManager::new());

        assert_eq!(app.subscription().units(), units + 1);
    }

    // Without storage and a path of the lists, as `App::initial` makes the app,
    // so the two tests below neither read nor write the real folder.

    #[test]
    fn loaded_lists_wait_on_welcome_until_they_are_opened() {
        for outcome in [
            LoadOutcome::Loaded(ListManager::new()),
            LoadOutcome::Missing,
        ] {
            let case = format!("{outcome:?}");
            let mut app = App::initial();

            let _ = app.update(Message::ListsLoaded(Ok(outcome)));

            assert!(app.lists.is_some(), "{case}");
            assert!(matches!(app.current_screen, Screen::Welcome), "{case}");

            let _ = app.update(Message::HomeOpened);

            assert!(matches!(app.current_screen, Screen::Home), "{case}");
        }
    }

    #[test]
    fn working_anyway_stays_on_welcome() {
        let error = StorageError::Deserialization {
            path: PathBuf::from("lists.json"),
            source: parser_error(),
        };
        let mut app = App::initial();
        let _ = app.update(Message::ListsLoaded(Err(Arc::new(error))));

        let _ = app.update(Message::WorkAnywayRequested);

        assert!(app.lists.is_some());
        assert!(app.current_error.is_none());
        assert!(matches!(app.current_screen, Screen::Welcome));
    }

    #[test]
    fn closing_settings_returns_to_the_selected_list() {
        let (mut app, list_id, ..) = app_with_a_card(WorkingMode::Normal);
        let _ = app.update(Message::ListSelected(list_id));
        let _ = app.update(Message::SettingsOpened);

        let _ = app.update(Message::SettingsClosed);

        assert!(matches!(app.current_screen, Screen::List));
        assert_eq!(app.selected_list, Some(list_id));
    }

    #[test]
    fn closing_settings_without_a_selected_list_returns_home() {
        let mut app = App::initial();
        let _ = app.update(Message::SettingsOpened);

        let _ = app.update(Message::SettingsClosed);

        assert!(matches!(app.current_screen, Screen::Home));
    }

    #[test]
    fn a_drop_on_another_place_marks_a_change() {
        let (mut app, list_id, column_id, card_id) = app_with_a_card(WorkingMode::Normal);
        let lists = app.lists.as_mut().unwrap();
        let list = lists.get_mut_by_id(list_id).unwrap();
        let other_column_id = list.add_column("Other").unwrap();
        let _ = app.update(Message::CardDragStarted(list_id, column_id, card_id));
        let _ = app.update(Message::DropPlaceHovered(1, Some((other_column_id, 0))));

        let _ = app.update(Message::DragReleased);

        assert!(app.dirty);
    }

    #[test]
    fn a_drop_on_the_own_place_marks_no_change() {
        let (_, list_id, column_id, card_id) = app_with_a_card(WorkingMode::Normal);
        let starts = [
            Message::ColumnDragStarted(list_id, column_id),
            Message::CardDragStarted(list_id, column_id, card_id),
        ];

        for start in starts {
            let case = format!("{start:?}");
            let (mut app, ..) = app_with_a_card(WorkingMode::Normal);
            let _ = app.update(start);
            assert!(app.drag.is_some(), "{case}");

            let _ = app.update(Message::DragReleased);

            assert!(!app.dirty, "{case}");
        }
    }

    /// An app with a list of two columns, sorted in ascending order by a number
    /// property, with no change to save. By place the first column holds `A` and
    /// `B`, of the values 3 and 1, and the second `C` and `D`, of the values 2
    /// and 4. Returns the IDs of the list and of the two columns.
    fn app_with_a_sorted_board() -> (App, u16, u8, u8) {
        let mut lists = ListManager::new();
        let list_id = lists.add("List").unwrap();
        let list = lists.get_mut_by_id(list_id).unwrap();
        let property_id = list
            .add_property("Estimate", PropertyKind::Number, &[])
            .unwrap();
        let first_id = list.add_column("First").unwrap();
        let second_id = list.add_column("Second").unwrap();
        let cards = [
            (first_id, "A", 3),
            (first_id, "B", 1),
            (second_id, "C", 2),
            (second_id, "D", 4),
        ];
        for (column_id, name, number) in cards {
            let card_id = list.add_card(column_id, name).unwrap();
            let value = Some(PropertyValue::Number(number));
            list.set_card_value(column_id, card_id, property_id, value)
                .unwrap();
        }
        list.set_card_sort(Some(CardSort {
            property_id,
            direction: SortDirection::Ascending,
        }))
        .unwrap();

        let mut app = App::initial();
        app.lists = Some(lists);

        (app, list_id, first_id, second_id)
    }

    /// Presses the card `name` of the column `column_id`.
    fn start_dragging(app: &mut App, list_id: u16, column_id: u8, name: &str) {
        let list = app.lists.as_ref().unwrap().get_by_id(list_id).unwrap();
        let card_id = list.get_card_by_name(column_id, name)[0].get_id();

        let _ = app.update(Message::CardDragStarted(list_id, column_id, card_id));
    }

    /// Moves the cursor over the position `position` of the column `column_id`.
    fn hover_card_position(app: &mut App, column_id: u8, position: u16) {
        // A card drag does not read the position of the column.
        let _ = app.update(Message::DropPlaceHovered(0, Some((column_id, position))));
    }

    fn card_target(app: &App) -> Option<(u8, u16)> {
        match app.drag {
            Some(Drag::Card { target, .. }) => target,
            _ => panic!("no card is dragged"),
        }
    }

    /// The names of the cards of the column `column_id` in the order that the
    /// board shows them without a drag.
    fn shown_names(app: &App, list_id: u16, column_id: u8) -> Vec<&str> {
        let list = app.lists.as_ref().unwrap().get_by_id(list_id).unwrap();
        let mut cards = list.get_column_by_id(column_id).unwrap().get_all_cards();
        list.sort_cards(&mut cards);

        cards.into_iter().map(Card::get_name).collect()
    }

    #[test]
    fn a_drop_in_the_own_column_of_a_sorted_list_changes_nothing() {
        let (mut app, list_id, first_id, _) = app_with_a_sorted_board();
        start_dragging(&mut app, list_id, first_id, "B");

        // The position of `A`, which without a sort would swap the two.
        hover_card_position(&mut app, first_id, 0);
        assert_eq!(card_target(&app), Some((first_id, 1)));
        let _ = app.update(Message::DragReleased);

        assert!(!app.dirty);
        let _ = app.update(Message::SortRequested(list_id));
        let _ = app.update(Message::SortPropertySelected(None));
        let _ = app.update(Message::SortFormSubmitted);
        assert_eq!(shown_names(&app, list_id, first_id), ["A", "B"]);
    }

    #[test]
    fn a_drop_in_another_column_of_a_sorted_list_appends_the_card() {
        let (mut app, list_id, first_id, second_id) = app_with_a_sorted_board();
        start_dragging(&mut app, list_id, first_id, "A");

        hover_card_position(&mut app, second_id, 0);
        assert_eq!(card_target(&app), Some((second_id, 2)));
        let _ = app.update(Message::DragReleased);

        assert!(app.dirty);
        assert_eq!(shown_names(&app, list_id, second_id), ["C", "A", "D"]);
        let _ = app.update(Message::SortRequested(list_id));
        let _ = app.update(Message::SortPropertySelected(None));
        let _ = app.update(Message::SortFormSubmitted);
        assert_eq!(shown_names(&app, list_id, second_id), ["C", "D", "A"]);
    }

    #[test]
    fn going_back_over_the_own_column_of_a_sorted_list_restores_the_place() {
        let (mut app, list_id, first_id, second_id) = app_with_a_sorted_board();
        start_dragging(&mut app, list_id, first_id, "B");
        hover_card_position(&mut app, second_id, 0);

        hover_card_position(&mut app, first_id, 0);

        assert_eq!(card_target(&app), Some((first_id, 1)));
        let _ = app.update(Message::DragReleased);
        assert!(!app.dirty);
    }

    #[test]
    fn without_a_sort_a_dragged_card_takes_the_hovered_place() {
        for to_second in [false, true] {
            let (mut app, list_id, first_id, second_id) = app_with_a_sorted_board();
            let lists = app.lists.as_mut().unwrap();
            let list = lists.get_mut_by_id(list_id).unwrap();
            list.set_card_sort(None).unwrap();
            let (target_id, expected): (u8, &[&str]) = if to_second {
                (second_id, &["C", "A", "D"])
            } else {
                (first_id, &["B", "A"])
            };
            start_dragging(&mut app, list_id, first_id, "A");

            hover_card_position(&mut app, target_id, 1);
            let _ = app.update(Message::DragReleased);

            assert!(app.dirty, "to the second column: {to_second}");
            assert_eq!(shown_names(&app, list_id, target_id), expected);
        }
    }

    #[test]
    fn read_only_opens_no_list_form() {
        let (mut app, ..) = app_with_a_card(WorkingMode::ReadOnly);

        let task = app.update(Message::CreateListRequested);

        assert!(app.list_form.is_none());
        assert_eq!(task.units(), 0);
    }

    #[test]
    fn read_only_starts_no_card_drag() {
        let (mut app, list_id, column_id, card_id) = app_with_a_card(WorkingMode::ReadOnly);

        let _ = app.update(Message::CardDragStarted(list_id, column_id, card_id));

        assert!(app.drag.is_none());
    }

    #[test]
    fn normal_mode_starts_a_card_drag() {
        let (mut app, list_id, column_id, card_id) = app_with_a_card(WorkingMode::Normal);

        let _ = app.update(Message::CardDragStarted(list_id, column_id, card_id));

        assert!(matches!(app.drag, Some(Drag::Card { .. })));
    }

    #[test]
    fn read_only_starts_no_save() {
        let (mut app, ..) = app_with_a_card(WorkingMode::ReadOnly);
        app.dirty = true;

        let task = app.update(Message::SaveRequested);

        assert_eq!(task.units(), 0);
        assert!(app.dirty);
        assert!(!app.save_in_progress);
    }

    /// An app with the dialog of a lock that another instance holds.
    fn locked_out_app() -> App {
        let error = StorageError::LockedByAnotherInstance {
            path: PathBuf::from("todify.lock"),
        };
        let mut app = App::initial();
        app.current_error = Some(OpenError::new(storage_open_error(error)));

        app
    }

    #[test]
    fn a_held_lock_can_be_answered_with_read_only_mode() {
        let mut app = locked_out_app();

        // Dropped without running, so nothing is read from the real folder.
        let task = app.update(Message::ReadOnlyRequested);

        assert_eq!(app.mode, WorkingMode::ReadOnly);
        assert!(app.current_error.is_none());
        assert!(app.local_storage.is_none());
        assert_eq!(task.units(), 1);
    }

    #[test]
    fn read_only_is_not_entered_without_a_held_lock() {
        let other_error =
            Error::DataFolderUnavailable(Arc::new(StorageError::DataDirectoryNotFound));

        for open_error in [None, Some(OpenError::new(other_error))] {
            let had_error = open_error.is_some();
            let mut app = App::initial();
            app.current_error = open_error;

            let task = app.update(Message::ReadOnlyRequested);

            assert_eq!(app.mode, WorkingMode::Normal);
            assert_eq!(app.current_error.is_some(), had_error);
            assert_eq!(task.units(), 0);
        }
    }

    // The tasks of the refresh tests are dropped without running, so nothing is
    // read from the real folder.

    #[test]
    fn read_only_starts_a_refresh() {
        let (mut app, ..) = app_with_a_card(WorkingMode::ReadOnly);

        let task = app.update(Message::RefreshRequested);

        assert_eq!(task.units(), 1);
        assert!(app.refresh_in_progress);
    }

    #[test]
    fn normal_mode_starts_no_refresh() {
        let (mut app, ..) = app_with_a_card(WorkingMode::Normal);
        app.dirty = true;

        let task = app.update(Message::RefreshRequested);

        assert_eq!(task.units(), 0);
        assert!(!app.refresh_in_progress);
        assert!(app.dirty);
    }

    #[test]
    fn no_refresh_starts_without_lists() {
        let mut app = App::initial();
        app.mode = WorkingMode::ReadOnly;

        let task = app.update(Message::RefreshRequested);

        assert_eq!(task.units(), 0);
        assert!(!app.refresh_in_progress);
    }

    #[test]
    fn no_refresh_starts_during_another_one() {
        let (mut app, ..) = app_with_a_card(WorkingMode::ReadOnly);
        app.refresh_in_progress = true;

        let task = app.update(Message::RefreshRequested);

        assert_eq!(task.units(), 0);
        assert!(app.refresh_in_progress);
    }

    /// An app in read-only mode that shows the list of [`app_with_a_card`] and
    /// waits for a refresh, and the ID of that list.
    fn refreshing_app() -> (App, u16) {
        let (mut app, list_id, ..) = app_with_a_card(WorkingMode::ReadOnly);
        app.current_screen = Screen::List;
        app.selected_list = Some(list_id);
        app.refresh_in_progress = true;

        (app, list_id)
    }

    /// The name of the list `list_id` in `app`. `None` without that list.
    fn name_of_list(app: &App, list_id: u16) -> Option<&str> {
        let list = app.lists.as_ref()?.get_by_id(list_id)?;

        Some(list.get_name())
    }

    /// Checks that a refresh with `result` that the user asked for ended, kept
    /// the lists of [`refreshing_app`] and showed the warning, and returns its
    /// detail.
    fn kept_lists_warning_detail(result: Result<LoadOutcome, Arc<StorageError>>) -> Option<String> {
        let (mut app, list_id) = refreshing_app();
        let _ = app.update(Message::RefreshRequested);

        let task = app.update(Message::ListsRefreshed(result, None));

        assert_eq!(task.units(), 0);
        assert!(!app.refresh_in_progress);
        assert_eq!(name_of_list(&app, list_id), Some("List"));
        assert_eq!(app.selected_list, Some(list_id));
        assert!(app.current_error.is_none());
        assert!(!app.dirty);

        let warning = app.warnings.current();
        assert!(matches!(warning, Some(Warning::ListsRefreshFailed(_))));

        warning.and_then(Warning::detail)
    }

    #[test]
    fn a_refresh_replaces_the_lists_and_keeps_the_selection() {
        let (mut app, list_id) = refreshing_app();
        let mut newer = app.lists.clone().unwrap();
        newer.rename(list_id, "Renamed").unwrap();

        let task = app.update(Message::ListsRefreshed(
            Ok(LoadOutcome::Loaded(newer)),
            None,
        ));

        assert_eq!(task.units(), 0);
        assert!(!app.refresh_in_progress);
        assert_eq!(name_of_list(&app, list_id), Some("Renamed"));
        assert_eq!(app.selected_list, Some(list_id));
        assert!(matches!(app.current_screen, Screen::List));
        assert!(app.warnings.current().is_none());
        assert!(!app.dirty);
    }

    #[test]
    fn a_refresh_clears_the_selection_of_a_deleted_list() {
        let (mut app, list_id) = refreshing_app();
        let mut newer = app.lists.clone().unwrap();
        newer.remove(list_id);

        let _ = app.update(Message::ListsRefreshed(
            Ok(LoadOutcome::Loaded(newer)),
            None,
        ));

        assert!(app.selected_list.is_none());
        assert!(matches!(app.current_screen, Screen::List));
    }

    #[test]
    fn a_missing_file_is_no_failure_without_lists_on_screen() {
        let mut app = App::initial();
        app.mode = WorkingMode::ReadOnly;
        app.lists = Some(ListManager::new());
        app.refresh_in_progress = true;

        let _ = app.update(Message::ListsRefreshed(Ok(LoadOutcome::Missing), None));

        assert!(!app.refresh_in_progress);
        assert!(app.warnings.current().is_none());
    }

    #[test]
    fn a_missing_file_keeps_the_lists_and_warns() {
        let detail = kept_lists_warning_detail(Ok(LoadOutcome::Missing));

        assert!(detail.is_none());
    }

    #[test]
    fn a_backup_keeps_the_lists_and_warns() {
        let backup = LoadOutcome::Recovered {
            manager: ListManager::new(),
            source: PathBuf::from("presave_lists.json"),
            kept_corrupt: None,
            directory_sync: DirectorySync::Done,
        };

        let detail = kept_lists_warning_detail(Ok(backup));

        assert!(detail.is_none());
    }

    #[test]
    fn a_failed_refresh_keeps_the_lists_and_warns_with_the_cause() {
        let error = StorageError::Io {
            path: PathBuf::from("lists.json"),
            source: io::Error::other("Permission denied"),
        };

        let detail = kept_lists_warning_detail(Err(Arc::new(error)));

        assert_eq!(detail.as_deref(), Some("lists.json: Permission denied"));
    }

    #[test]
    fn a_new_refresh_starts_after_a_failed_one() {
        let (mut app, ..) = app_with_a_card(WorkingMode::ReadOnly);
        let _ = app.update(Message::RefreshRequested);
        let error = Arc::new(StorageError::DataDirectoryNotFound);
        let _ = app.update(Message::ListsRefreshed(Err(error), None));

        let task = app.update(Message::RefreshRequested);

        assert_eq!(task.units(), 1);
    }

    /// Starts an automatic refresh of `app` and ends it with an error.
    fn fail_an_automatic_refresh(app: &mut App) {
        let error = Arc::new(StorageError::DataDirectoryNotFound);

        let _ = app.update(Message::AutoRefreshDue);
        let _ = app.update(Message::ListsRefreshed(Err(error), None));
    }

    /// Whether the visible toast of `app` tells about a failed refresh.
    fn shows_refresh_warning(app: &App) -> bool {
        matches!(app.warnings.current(), Some(Warning::ListsRefreshFailed(_)))
    }

    #[test]
    fn an_automatic_refresh_starts_only_in_read_only_mode() {
        for (mode, units) in [(WorkingMode::ReadOnly, 1), (WorkingMode::Normal, 0)] {
            let (mut app, ..) = app_with_a_card(mode);

            let task = app.update(Message::AutoRefreshDue);

            assert_eq!(task.units(), units, "{mode:?}");
        }
    }

    #[test]
    fn only_read_only_mode_with_lists_listens_for_an_automatic_refresh() {
        let (normal, ..) = app_with_a_card(WorkingMode::Normal);
        let (read_only, ..) = app_with_a_card(WorkingMode::ReadOnly);
        let mut without_lists = App::initial();
        without_lists.mode = WorkingMode::ReadOnly;
        let normal_units = normal.subscription().units();

        // The timer and the focus listener.
        assert_eq!(read_only.subscription().units(), normal_units + 2);
        assert_eq!(without_lists.subscription().units(), normal_units);
    }

    #[test]
    fn only_the_second_automatic_failure_in_a_row_warns() {
        let (mut app, ..) = app_with_a_card(WorkingMode::ReadOnly);

        fail_an_automatic_refresh(&mut app);
        assert!(!shows_refresh_warning(&app));

        fail_an_automatic_refresh(&mut app);
        assert!(shows_refresh_warning(&app));

        // Closed first, so the queue cannot be what skips the next one.
        let _ = app.update(Message::ToastDismissed);
        fail_an_automatic_refresh(&mut app);
        assert!(!shows_refresh_warning(&app));
    }

    #[test]
    fn a_successful_refresh_starts_a_new_series_of_failures() {
        let (mut app, ..) = app_with_a_card(WorkingMode::ReadOnly);
        fail_an_automatic_refresh(&mut app);
        let lists = app.lists.clone().unwrap();

        let _ = app.update(Message::ListsRefreshed(
            Ok(LoadOutcome::Loaded(lists)),
            None,
        ));

        fail_an_automatic_refresh(&mut app);
        assert!(!shows_refresh_warning(&app));
        fail_an_automatic_refresh(&mut app);
        assert!(shows_refresh_warning(&app));
    }

    #[test]
    fn a_missing_file_without_lists_on_screen_ends_the_series() {
        let mut app = App::initial();
        app.mode = WorkingMode::ReadOnly;
        app.lists = Some(ListManager::new());
        fail_an_automatic_refresh(&mut app);

        let _ = app.update(Message::ListsRefreshed(Ok(LoadOutcome::Missing), None));

        fail_an_automatic_refresh(&mut app);
        assert!(!shows_refresh_warning(&app));
    }

    #[test]
    fn a_failure_after_a_requested_refresh_warns_at_once() {
        let (mut app, ..) = app_with_a_card(WorkingMode::ReadOnly);
        // A series that has already had its toast.
        fail_an_automatic_refresh(&mut app);
        fail_an_automatic_refresh(&mut app);
        let _ = app.update(Message::ToastDismissed);

        let _ = app.update(Message::RefreshRequested);
        let error = Arc::new(StorageError::DataDirectoryNotFound);
        let _ = app.update(Message::ListsRefreshed(Err(error), None));

        assert!(shows_refresh_warning(&app));
    }

    #[test]
    fn a_request_during_an_automatic_refresh_makes_its_failure_warn() {
        let (mut app, ..) = app_with_a_card(WorkingMode::ReadOnly);
        let _ = app.update(Message::AutoRefreshDue);

        let task = app.update(Message::RefreshRequested);
        let error = Arc::new(StorageError::DataDirectoryNotFound);
        let _ = app.update(Message::ListsRefreshed(Err(error), None));

        assert_eq!(task.units(), 0);
        assert!(shows_refresh_warning(&app));
    }

    #[test]
    fn after_a_start_from_a_backup_the_automatic_refresh_is_silent() {
        let mut app = App::initial();
        app.mode = WorkingMode::ReadOnly;
        let backup = LoadOutcome::Recovered {
            manager: ListManager::new(),
            source: PathBuf::from("presave_lists.json"),
            kept_corrupt: None,
            directory_sync: DirectorySync::Done,
        };
        let _ = app.update(Message::ListsLoaded(Ok(backup)));
        let _ = app.update(Message::ToastDismissed);

        fail_an_automatic_refresh(&mut app);
        fail_an_automatic_refresh(&mut app);

        assert!(app.warnings.current().is_none());
    }

    #[test]
    fn normal_mode_counts_no_requested_refresh() {
        let (mut app, ..) = app_with_a_card(WorkingMode::Normal);

        let _ = app.update(Message::RefreshRequested);

        assert_eq!(app.failed_refreshes, 0);
    }

    #[test]
    fn the_count_of_failed_refreshes_does_not_overflow() {
        let (mut app, ..) = app_with_a_card(WorkingMode::ReadOnly);
        app.failed_refreshes = u8::MAX;

        fail_an_automatic_refresh(&mut app);

        assert_eq!(app.failed_refreshes, u8::MAX);
        assert!(!shows_refresh_warning(&app));
    }

    /// The message for the window event `event`.
    fn window_event_message(event: window::Event) -> Option<Message> {
        let event = Event::Window(event);

        focus_message(event, event::Status::Ignored, window::Id::unique())
    }

    #[test]
    fn getting_the_focus_requests_an_automatic_refresh() {
        let message = window_event_message(window::Event::Focused);

        assert!(matches!(message, Some(Message::AutoRefreshDue)));
    }

    #[test]
    fn other_window_events_request_nothing() {
        let events = [
            window::Event::Unfocused,
            window::Event::Moved(Point::ORIGIN),
            window::Event::CloseRequested,
        ];

        for event in events {
            let case = format!("{event:?}");

            assert!(window_event_message(event).is_none(), "{case}");
        }
    }

    // The storage of the tests below is only in a temporary directory. Each test
    // makes the directory before the app, so the app is dropped first and closes
    // the lock file before the directory is removed.

    /// A storage that holds the lock in `directory`.
    fn storage_in(directory: &TempDir) -> Arc<LocalStorage> {
        let data_directory = directory.path().to_path_buf();

        Arc::new(LocalStorage::with_data_directory(data_directory).unwrap())
    }

    /// Whether nothing holds the lock in `directory`. The try takes the lock and
    /// gives it back at once.
    fn lock_is_free(directory: &TempDir) -> bool {
        LocalStorage::with_data_directory(directory.path().to_path_buf()).is_ok()
    }

    /// An app with a storage in `directory` and one change that waits for the
    /// autosave, and the number of its countdown.
    fn changed_app(directory: &TempDir) -> (App, u64) {
        let (mut app, ..) = app_with_a_card(WorkingMode::Normal);
        app.local_storage = Some(storage_in(directory));
        app.mark_changed();
        let number = app.autosave_number().unwrap();

        (app, number)
    }

    /// Ends the running save of `app` with an error.
    fn fail_the_save(app: &mut App) {
        let error = Arc::new(StorageError::DataDirectoryNotFound);

        let _ = app.update(Message::ListsSaved(Err(error)));
    }

    #[test]
    fn only_a_change_adds_the_autosave_timer() {
        let (mut app, ..) = app_with_a_card(WorkingMode::Normal);
        let unchanged_units = app.subscription().units();
        assert_eq!(unchanged_units, App::initial().subscription().units());

        app.mark_changed();

        assert_eq!(app.subscription().units(), unchanged_units + 1);
    }

    #[test]
    fn the_current_number_starts_a_save() {
        let directory = TempDir::new().unwrap();
        let (mut app, number) = changed_app(&directory);

        let task = app.update(Message::AutosaveDue(number));

        assert_eq!(task.units(), 1);
        assert!(!app.dirty);
        assert!(app.save_in_progress);
        assert!(app.autosave.number().is_none());
    }

    #[test]
    fn an_old_number_starts_no_save() {
        let directory = TempDir::new().unwrap();
        let (mut app, old_number) = changed_app(&directory);
        app.mark_changed();

        let task = app.update(Message::AutosaveDue(old_number));

        assert_eq!(task.units(), 0);
        assert!(app.dirty);
        assert!(!app.save_in_progress);
        assert!(app.autosave_number().is_some());
    }

    #[test]
    fn a_requested_save_stops_the_countdown() {
        let directory = TempDir::new().unwrap();
        let (mut app, _) = changed_app(&directory);

        let task = app.update(Message::SaveRequested);

        assert_eq!(task.units(), 1);
        assert!(app.autosave.number().is_none());
    }

    #[test]
    fn the_open_question_holds_the_countdown_back() {
        let directory = TempDir::new().unwrap();
        let (mut app, number) = changed_app(&directory);
        let units = app.subscription().units();
        let _ = app.update(Message::CloseRequested(window::Id::unique()));

        let task = app.update(Message::AutosaveDue(number));

        assert_eq!(task.units(), 0);
        assert!(app.dirty);
        assert!(app.close_question.is_some());
        assert_eq!(app.subscription().units(), units - 1);

        let _ = app.update(Message::ClosingCancelled);

        assert_eq!(app.autosave_number(), Some(number));
        assert_eq!(app.subscription().units(), units);
    }

    #[test]
    fn after_a_failed_save_the_next_change_starts_the_countdown() {
        let directory = TempDir::new().unwrap();
        let (mut app, number) = changed_app(&directory);
        let _ = app.update(Message::AutosaveDue(number));

        fail_the_save(&mut app);

        assert!(app.dirty);
        assert!(app.autosave.number().is_none());
        app.mark_changed();
        assert!(app.autosave_number().is_some());
    }

    #[test]
    fn a_failed_save_stops_the_countdown_of_a_change_made_during_it() {
        // A waiting close takes another branch of the failure.
        for waiting_close in [false, true] {
            let directory = TempDir::new().unwrap();
            let (mut app, number) = changed_app(&directory);
            let _ = app.update(Message::AutosaveDue(number));
            app.mark_changed();
            if waiting_close {
                let _ = app.update(Message::CloseRequested(window::Id::unique()));
            }

            fail_the_save(&mut app);

            assert!(app.dirty, "{waiting_close}");
            assert!(app.autosave.number().is_none(), "{waiting_close}");
            app.mark_changed();
            assert!(app.autosave.number().is_some(), "{waiting_close}");
        }
    }

    /// Ends the running save of `app` with success.
    fn finish_the_save(app: &mut App) {
        let _ = app.update(Message::ListsSaved(Ok(DirectorySync::Done)));
    }

    /// Changes the lists of `app` and lets the autosave start a save of them.
    fn start_an_autosave(app: &mut App) {
        app.mark_changed();
        let number = app.autosave_number().unwrap();

        let _ = app.update(Message::AutosaveDue(number));
    }

    /// Whether the visible toast of `app` tells about a failed autosave.
    fn shows_autosave_warning(app: &App) -> bool {
        matches!(app.warnings.current(), Some(Warning::AutosaveFailed(_)))
    }

    /// Whether `app` shows the dialog of a failed save.
    fn shows_save_dialog(app: &App) -> bool {
        matches!(
            app.current_error,
            Some(OpenError {
                error: Error::ListsSaveFailed(_),
                ..
            })
        )
    }

    #[test]
    fn a_failed_autosave_shows_a_toast_and_no_dialog() {
        let directory = TempDir::new().unwrap();
        let (mut app, number) = changed_app(&directory);
        let _ = app.update(Message::AutosaveDue(number));

        fail_the_save(&mut app);

        assert!(shows_autosave_warning(&app));
        assert!(app.current_error.is_none());
    }

    #[test]
    fn a_failed_requested_save_and_retry_open_the_dialog_and_show_no_toast() {
        let directory = TempDir::new().unwrap();
        let (mut app, _) = changed_app(&directory);
        let _ = app.update(Message::SaveRequested);

        fail_the_save(&mut app);

        assert!(shows_save_dialog(&app));
        assert!(app.warnings.current().is_none());

        let task = app.update(Message::ErrorRetryRequested);
        assert_eq!(task.units(), 1);
        fail_the_save(&mut app);

        assert!(shows_save_dialog(&app));
        assert!(app.warnings.current().is_none());
    }

    #[test]
    fn a_save_requested_during_an_autosave_opens_the_dialog_when_it_fails() {
        let directory = TempDir::new().unwrap();
        let (mut app, number) = changed_app(&directory);
        let _ = app.update(Message::AutosaveDue(number));

        let task = app.update(Message::SaveRequested);
        assert_eq!(task.units(), 0);
        fail_the_save(&mut app);

        assert!(shows_save_dialog(&app));
        assert!(app.warnings.current().is_none());
    }

    #[test]
    fn a_request_stays_for_the_save_that_follows_at_once() {
        let directory = TempDir::new().unwrap();
        let (mut app, number) = changed_app(&directory);
        let _ = app.update(Message::AutosaveDue(number));
        // A change and Ctrl+S while the autosave runs.
        app.mark_changed();
        let _ = app.update(Message::SaveRequested);

        finish_the_save(&mut app);
        assert!(app.save_in_progress);
        fail_the_save(&mut app);

        assert!(shows_save_dialog(&app));
        assert!(app.warnings.current().is_none());
    }

    #[test]
    fn after_a_requested_save_a_failed_autosave_shows_a_toast_again() {
        for requested_save_fails in [true, false] {
            let directory = TempDir::new().unwrap();
            let (mut app, _) = changed_app(&directory);
            let _ = app.update(Message::SaveRequested);
            if requested_save_fails {
                fail_the_save(&mut app);
                let _ = app.update(Message::ErrorDismissed);
            } else {
                finish_the_save(&mut app);
            }

            start_an_autosave(&mut app);
            fail_the_save(&mut app);

            assert!(shows_autosave_warning(&app), "{requested_save_fails}");
            assert!(app.current_error.is_none(), "{requested_save_fails}");
        }
    }

    #[test]
    fn a_save_request_without_changes_is_not_remembered() {
        let (mut app, ..) = app_with_a_card(WorkingMode::Normal);

        let task = app.update(Message::SaveRequested);

        assert_eq!(task.units(), 0);
        assert!(!app.save_requested);
    }

    #[test]
    fn saving_and_closing_counts_as_a_request() {
        let directory = TempDir::new().unwrap();
        let (mut app, _) = changed_app(&directory);
        let _ = app.update(Message::CloseRequested(window::Id::unique()));

        let _ = app.update(Message::SaveAndCloseRequested);

        assert!(app.save_requested);
    }

    #[test]
    fn a_failed_autosave_with_a_waiting_close_asks_and_shows_no_toast() {
        let directory = TempDir::new().unwrap();
        let (mut app, number) = changed_app(&directory);
        let _ = app.update(Message::AutosaveDue(number));
        let _ = app.update(Message::CloseRequested(window::Id::unique()));

        fail_the_save(&mut app);

        let question = app.close_question.as_ref();
        assert!(question.is_some_and(|question| question.save_failed));
        assert!(app.warnings.current().is_none());
        assert!(app.current_error.is_none());
    }

    #[test]
    fn a_failure_told_by_the_question_forgets_the_request() {
        // With a waiting close and with a question that is already open.
        for waiting_close in [true, false] {
            let directory = TempDir::new().unwrap();
            let (mut app, _) = changed_app(&directory);
            if waiting_close {
                let _ = app.update(Message::SaveRequested);
                let _ = app.update(Message::CloseRequested(window::Id::unique()));
            } else {
                let _ = app.update(Message::CloseRequested(window::Id::unique()));
                let _ = app.update(Message::SaveRequested);
            }
            assert!(app.save_requested, "{waiting_close}");

            fail_the_save(&mut app);

            assert!(!app.save_requested, "{waiting_close}");
            assert!(app.close_question.is_some(), "{waiting_close}");
        }
    }

    #[test]
    fn a_successful_save_removes_the_autosave_toast() {
        // Also when a change made during that save starts the next one at once.
        for changed_during_save in [false, true] {
            let directory = TempDir::new().unwrap();
            let (mut app, number) = changed_app(&directory);
            let _ = app.update(Message::AutosaveDue(number));
            fail_the_save(&mut app);
            start_an_autosave(&mut app);
            if changed_during_save {
                app.mark_changed();
            }

            finish_the_save(&mut app);

            assert!(app.warnings.current().is_none(), "{changed_during_save}");
            assert_eq!(app.save_in_progress, changed_during_save);
        }
    }

    #[test]
    fn read_only_saves_nothing_when_the_autosave_is_due() {
        let directory = TempDir::new().unwrap();
        // With a change and a storage, so only the mode can stop the save.
        let (mut app, number) = changed_app(&directory);
        app.mode = WorkingMode::ReadOnly;

        let task = app.update(Message::AutosaveDue(number));

        assert_eq!(task.units(), 0);
        assert!(app.dirty);
        assert!(!app.save_in_progress);
    }

    #[test]
    fn a_refresh_with_the_lock_ends_read_only_mode() {
        let directory = TempDir::new().unwrap();
        let (mut app, list_id) = refreshing_app();
        app.failed_refreshes = 1;
        let mut newer = app.lists.clone().unwrap();
        newer.rename(list_id, "Renamed").unwrap();
        let result = Ok(LoadOutcome::Loaded(newer));

        let storage = storage_in(&directory);
        let task = app.update(Message::ListsRefreshed(result, Some(storage)));

        // The startup snapshot.
        assert_eq!(task.units(), 1);
        assert_eq!(app.mode, WorkingMode::Normal);
        assert!(app.local_storage.is_some());
        assert!(!lock_is_free(&directory));
        assert_eq!(name_of_list(&app, list_id), Some("Renamed"));
        assert_eq!(app.selected_list, Some(list_id));
        assert_eq!(app.failed_refreshes, 0);
        assert!(!app.refresh_in_progress);
        assert!(!app.dirty);
        assert!(app.warnings.current().is_none());
        assert_eq!(app.update(Message::AutoRefreshDue).units(), 0);
    }

    #[test]
    fn leaving_read_only_mode_clears_the_selection_of_a_deleted_list() {
        let directory = TempDir::new().unwrap();
        let (mut app, list_id) = refreshing_app();
        let mut newer = app.lists.clone().unwrap();
        newer.remove(list_id);
        let result = Ok(LoadOutcome::Loaded(newer));

        let storage = storage_in(&directory);
        let _ = app.update(Message::ListsRefreshed(result, Some(storage)));

        assert_eq!(app.mode, WorkingMode::Normal);
        assert!(app.selected_list.is_none());
    }

    #[test]
    fn after_leaving_read_only_mode_the_lists_can_change_and_be_saved() {
        let directory = TempDir::new().unwrap();
        let (mut app, ..) = refreshing_app();
        let result = Ok(LoadOutcome::Loaded(app.lists.clone().unwrap()));
        let storage = storage_in(&directory);
        let _ = app.update(Message::ListsRefreshed(result, Some(storage)));

        let _ = app.update(Message::CreateListRequested);
        assert!(app.list_form.is_some());
        let _ = app.update(Message::ListNameChanged("New".to_owned()));
        let _ = app.update(Message::ListFormSubmitted);
        assert!(app.dirty);

        let _ = app.update(Message::CloseRequested(window::Id::unique()));
        assert!(app.close_question.is_some());
        let _ = app.update(Message::ClosingCancelled);

        let task = app.update(Message::SaveRequested);
        assert_eq!(task.units(), 1);
        assert!(app.save_in_progress);
    }

    #[test]
    fn a_missing_file_with_the_lock_ends_read_only_mode_without_a_snapshot() {
        let directory = TempDir::new().unwrap();
        let mut app = App::initial();
        app.mode = WorkingMode::ReadOnly;
        app.lists = Some(ListManager::new());
        app.refresh_in_progress = true;
        app.failed_refreshes = 1;
        let result = Ok(LoadOutcome::Missing);

        let storage = storage_in(&directory);
        let task = app.update(Message::ListsRefreshed(result, Some(storage)));

        assert_eq!(task.units(), 0);
        assert_eq!(app.mode, WorkingMode::Normal);
        assert!(app.local_storage.is_some());
        assert_eq!(app.failed_refreshes, 0);
        assert!(!app.dirty);
    }

    #[test]
    fn a_failed_takeover_stays_read_only_and_releases_the_lock() {
        let backup = LoadOutcome::Recovered {
            manager: ListManager::new(),
            source: PathBuf::from("presave_lists.json"),
            kept_corrupt: None,
            directory_sync: DirectorySync::Done,
        };
        let results = [
            Ok(backup),
            // A failure here, because there is a list on screen.
            Ok(LoadOutcome::Missing),
            Err(Arc::new(StorageError::DataDirectoryNotFound)),
        ];

        for result in results {
            let case = format!("{result:?}");
            let directory = TempDir::new().unwrap();
            let (mut app, list_id) = refreshing_app();

            let storage = storage_in(&directory);
            let task = app.update(Message::ListsRefreshed(result, Some(storage)));

            assert_eq!(task.units(), 0, "{case}");
            assert_eq!(app.mode, WorkingMode::ReadOnly, "{case}");
            assert!(app.local_storage.is_none(), "{case}");
            assert!(lock_is_free(&directory), "{case}");
            assert_eq!(name_of_list(&app, list_id), Some("List"), "{case}");
            assert_eq!(app.failed_refreshes, 1, "{case}");
        }
    }

    #[test]
    fn a_refresh_without_the_lock_stays_in_read_only_mode() {
        let (mut app, ..) = refreshing_app();
        let result = Ok(LoadOutcome::Loaded(app.lists.clone().unwrap()));

        let task = app.update(Message::ListsRefreshed(result, None));

        assert_eq!(task.units(), 0);
        assert_eq!(app.mode, WorkingMode::ReadOnly);
        assert!(app.local_storage.is_none());
    }

    /// An app in normal mode with the lists `A` (ID 0) and `B` (ID 1).
    fn app_with_two_lists() -> App {
        let mut lists = ListManager::new();
        lists.add("A").unwrap();
        lists.add("B").unwrap();

        let mut app = App::initial();
        app.lists = Some(lists);

        app
    }

    /// The IDs and names of the lists that the open save dialog of `app` is for.
    /// `None` without that dialog.
    fn lists_to_export(app: &App) -> Option<Vec<(u16, &str)>> {
        let FileDialog::Export(lists) = app.file_dialog.as_ref()? else {
            return None;
        };

        Some(
            lists
                .get_all()
                .into_iter()
                .map(|list| (list.get_id(), list.get_name()))
                .collect(),
        )
    }

    // The tasks of the export tests are dropped without running, so no dialog
    // opens and no file is written.

    #[test]
    fn exporting_a_list_closes_the_menu_and_keeps_only_that_list() {
        let mut app = app_with_two_lists();
        let _ = app.update(Message::ListMenuOpened(1));

        let task = app.update(Message::ExportListRequested(1));

        assert_eq!(task.units(), 1);
        assert!(app.context_menu.is_none());
        assert_eq!(lists_to_export(&app), Some(vec![(1, "B")]));
    }

    #[test]
    fn exporting_all_keeps_every_list() {
        let mut app = app_with_two_lists();

        let task = app.update(Message::ExportAllRequested);

        assert_eq!(task.units(), 1);
        assert_eq!(lists_to_export(&app), Some(vec![(0, "A"), (1, "B")]));
    }

    #[test]
    fn a_missing_list_or_an_empty_app_opens_no_save_dialog() {
        let mut empty = App::initial();
        empty.lists = Some(ListManager::new());
        let cases = [
            (app_with_two_lists(), Message::ExportListRequested(7)),
            (empty, Message::ExportAllRequested),
            (App::initial(), Message::ExportListRequested(0)),
            (App::initial(), Message::ExportAllRequested),
        ];

        for (mut app, message) in cases {
            let case = format!("{message:?}");

            let task = app.update(message);

            assert_eq!(task.units(), 0, "{case}");
            assert!(app.file_dialog.is_none(), "{case}");
        }
    }

    #[test]
    fn a_second_request_changes_nothing_while_the_save_dialog_is_open() {
        let mut app = app_with_two_lists();
        let _ = app.update(Message::ExportListRequested(1));

        for message in [Message::ExportAllRequested, Message::ExportListRequested(0)] {
            let case = format!("{message:?}");

            let task = app.update(message);

            assert_eq!(task.units(), 0, "{case}");
            assert_eq!(lists_to_export(&app), Some(vec![(1, "B")]), "{case}");
        }
    }

    #[test]
    fn a_chosen_path_starts_the_export_and_forgets_the_dialog() {
        let mut app = app_with_two_lists();
        let _ = app.update(Message::ExportAllRequested);
        let path = Some(PathBuf::from("export.json"));

        let task = app.update(Message::ExportPathChosen(path));

        assert_eq!(task.units(), 1);
        assert!(app.file_dialog.is_none());
    }

    #[test]
    fn a_cancelled_save_dialog_shows_no_error_and_another_can_open() {
        let mut app = app_with_two_lists();
        let _ = app.update(Message::ExportAllRequested);

        let task = app.update(Message::ExportPathChosen(None));

        assert_eq!(task.units(), 0);
        assert!(app.file_dialog.is_none());
        assert!(app.current_error.is_none());
        assert_eq!(app.update(Message::ExportAllRequested).units(), 1);
    }

    #[test]
    fn a_failed_export_opens_its_dialog_until_dismissed() {
        let mut app = app_with_two_lists();
        let error = Arc::new(TransferError::InsideDataDirectory {
            path: PathBuf::from("lists.json"),
        });

        let _ = app.update(Message::ListsExported(Err(error)));

        assert!(matches!(
            app.current_error,
            Some(OpenError {
                error: Error::ListsExportFailed(_),
                details_expanded: false,
            })
        ));

        let _ = app.update(Message::ErrorDismissed);

        assert!(app.current_error.is_none());
    }

    #[test]
    fn an_export_is_no_change_and_starts_no_autosave() {
        let failed = Err(Arc::new(TransferError::ListIdLimitReached));

        for result in [Ok(()), failed] {
            let case = format!("{result:?}");
            let mut app = app_with_two_lists();
            let _ = app.update(Message::ExportAllRequested);
            let path = Some(PathBuf::from("export.json"));
            let _ = app.update(Message::ExportPathChosen(path));
            let succeeded = result.is_ok();

            let task = app.update(Message::ListsExported(result));

            assert_eq!(task.units(), 0, "{case}");
            assert_eq!(app.current_error.is_none(), succeeded, "{case}");
            assert!(!app.dirty, "{case}");
            assert!(app.autosave.number().is_none(), "{case}");
            assert!(!app.save_in_progress, "{case}");
        }
    }

    #[test]
    fn read_only_opens_the_menu_of_a_list() {
        let (mut app, list_id, ..) = app_with_a_card(WorkingMode::ReadOnly);

        let _ = app.update(Message::ListMenuOpened(list_id));

        assert!(matches!(
            app.context_menu,
            Some(ContextMenu {
                target: MenuTarget::List(id),
                ..
            }) if id == list_id
        ));
    }

    #[test]
    fn read_only_opens_no_menu_of_a_column_or_a_card() {
        let (mut app, list_id, column_id, card_id) = app_with_a_card(WorkingMode::ReadOnly);
        let messages = [
            Message::ColumnMenuOpened(list_id, column_id),
            Message::CardMenuOpened(list_id, column_id, card_id),
        ];

        for message in messages {
            let case = format!("{message:?}");

            let _ = app.update(message);

            assert!(app.context_menu.is_none(), "{case}");
        }
    }

    #[test]
    fn the_menu_of_a_list_can_rename_export_and_delete_it() {
        let items = list_menu_items(3, WorkingMode::Normal);

        assert!(matches!(
            items.as_slice(),
            [
                (
                    "Rename",
                    context_menu::ItemKind::Normal,
                    Message::RenameListRequested(3)
                ),
                (
                    "Export",
                    context_menu::ItemKind::Normal,
                    Message::ExportListRequested(3)
                ),
                (
                    "Delete",
                    context_menu::ItemKind::Danger,
                    Message::DeleteListRequested(3)
                ),
            ]
        ));
    }

    #[test]
    fn in_read_only_mode_the_menu_of_a_list_can_only_export_it() {
        let items = list_menu_items(3, WorkingMode::ReadOnly);

        assert!(matches!(
            items.as_slice(),
            [(
                "Export",
                context_menu::ItemKind::Normal,
                Message::ExportListRequested(3)
            )]
        ));
    }

    #[test]
    fn read_only_renames_and_deletes_nothing_from_the_menu_of_a_list() {
        let (mut app, list_id, ..) = app_with_a_card(WorkingMode::ReadOnly);
        let _ = app.update(Message::ListMenuOpened(list_id));
        let messages = [
            Message::RenameListRequested(list_id),
            Message::DeleteListRequested(list_id),
        ];

        for message in messages {
            let case = format!("{message:?}");

            let task = app.update(message);

            assert_eq!(task.units(), 0, "{case}");
            assert!(app.list_form.is_none(), "{case}");
            assert!(app.pending_action.is_none(), "{case}");
            assert_eq!(name_of_list(&app, list_id), Some("List"), "{case}");
        }
    }

    #[test]
    fn read_only_exports_without_a_storage_and_changes_nothing() {
        let cases = [
            (Message::ExportListRequested(1), vec![(1, "B")]),
            (Message::ExportAllRequested, vec![(0, "A"), (1, "B")]),
        ];

        for (message, exported) in cases {
            let case = format!("{message:?}");
            let mut app = app_with_two_lists();
            app.mode = WorkingMode::ReadOnly;

            let dialog = app.update(message);

            assert_eq!(dialog.units(), 1, "{case}");
            assert_eq!(lists_to_export(&app), Some(exported), "{case}");

            let path = Some(PathBuf::from("export.json"));
            let write = app.update(Message::ExportPathChosen(path));

            assert_eq!(write.units(), 1, "{case}");
            assert!(app.file_dialog.is_none(), "{case}");

            let _ = app.update(Message::ListsExported(Ok(())));

            assert!(app.local_storage.is_none(), "{case}");
            assert!(app.current_error.is_none(), "{case}");
            assert!(!app.dirty, "{case}");
            assert!(app.autosave.number().is_none(), "{case}");
        }
    }

    #[test]
    fn a_menu_opened_in_read_only_mode_gets_every_item_with_the_lock() {
        let directory = TempDir::new().unwrap();
        let (mut app, list_id) = refreshing_app();
        let _ = app.update(Message::ListMenuOpened(list_id));
        let result = Ok(LoadOutcome::Loaded(app.lists.clone().unwrap()));

        let storage = storage_in(&directory);
        let _ = app.update(Message::ListsRefreshed(result, Some(storage)));

        assert!(matches!(
            app.context_menu,
            Some(ContextMenu {
                target: MenuTarget::List(id),
                ..
            }) if id == list_id
        ));
        assert_eq!(list_menu_items(list_id, app.mode).len(), 3);
    }

    #[test]
    fn exporting_a_list_that_a_refresh_removed_only_closes_the_menu() {
        let (mut app, list_id) = refreshing_app();
        let _ = app.update(Message::ListMenuOpened(list_id));
        let mut newer = app.lists.clone().unwrap();
        newer.remove(list_id);
        let _ = app.update(Message::ListsRefreshed(
            Ok(LoadOutcome::Loaded(newer)),
            None,
        ));

        let task = app.update(Message::ExportListRequested(list_id));

        assert_eq!(task.units(), 0);
        assert!(app.context_menu.is_none());
        assert!(app.file_dialog.is_none());
    }

    #[test]
    fn every_transfer_error_has_its_detail() {
        let path = || PathBuf::from("export.json");
        let cases = [
            (
                TransferError::Storage(StorageError::Io {
                    path: path(),
                    source: io::Error::other("Permission denied"),
                }),
                "export.json: Permission denied",
            ),
            (
                TransferError::InsideDataDirectory { path: path() },
                "export.json: an export cannot go into the data folder of Todify",
            ),
            (
                TransferError::NoLists { path: path() },
                "export.json: the file holds no list",
            ),
            (
                TransferError::InconsistentLists { path: path() },
                "export.json: the lists in the file contradict themselves",
            ),
            (
                TransferError::ListIdLimitReached,
                "There are not enough list IDs left for the imported lists.",
            ),
        ];

        for (error, detail) in cases {
            assert_eq!(transfer_error_detail(&error), detail);
        }
    }

    /// Lists with `names`, read back from a file in a temporary directory,
    /// which is the only way to make [`ImportedLists`].
    fn imported_lists(names: &[&str]) -> ImportedLists {
        let mut lists = ListManager::new();
        for name in names {
            lists.add(name).unwrap();
        }

        imported_from(&lists)
    }

    /// As [`imported_lists`], with `lists` and their content.
    fn imported_from(lists: &ListManager) -> ImportedLists {
        let directory = TempDir::new().unwrap();
        let path = directory.path().join("import.json");
        export_lists(lists, &path).unwrap();

        read_lists(&path).unwrap()
    }

    /// [`app_with_two_lists`] with the open question about an imported list
    /// with the name `A`.
    fn app_with_an_import_question() -> App {
        let mut app = app_with_two_lists();
        let _ = app.update(Message::ImportRead(Ok(imported_lists(&["A"]))));

        app
    }

    /// Opens every form and dialog of a list and starts a drag, then the
    /// confirm dialog and the context menu.
    fn open_everything(app: &mut App, list_id: u16, column_id: u8, card_id: u16) {
        let messages = [
            Message::CardDragStarted(list_id, column_id, card_id),
            Message::CreateListRequested,
            Message::CreateColumnRequested(list_id),
            Message::CreateCardRequested(list_id, column_id),
            Message::PropertiesRequested(list_id),
            Message::SortRequested(list_id),
            Message::DeleteCardRequested(list_id, column_id, card_id),
            Message::ListMenuOpened(list_id),
        ];

        for message in messages {
            let _ = app.update(message);
        }
    }

    /// Whether `app` has each of these open: the list, column and card forms,
    /// the Properties and sort dialogs, and a drag.
    fn open_forms_and_drag(app: &App) -> [bool; 6] {
        [
            app.list_form.is_some(),
            app.column_form.is_some(),
            app.card_form.is_some(),
            app.properties_dialog.is_some(),
            app.sort_form.is_some(),
            app.drag.is_some(),
        ]
    }

    /// The names of the lists of `app`, ordered by ID.
    fn list_names(app: &App) -> Vec<&str> {
        let lists = app.lists.as_ref().unwrap();

        lists.get_all().into_iter().map(List::get_name).collect()
    }

    /// Whether `app` shows the dialog of a failed import, with its detail
    /// hidden.
    fn shows_import_dialog(app: &App) -> bool {
        matches!(
            app.current_error,
            Some(OpenError {
                error: Error::ListsImportFailed(_),
                details_expanded: false,
            })
        )
    }

    // The tasks of the import tests are dropped without running, so no dialog
    // opens and the chosen path is never read.

    #[test]
    fn requesting_an_import_opens_one_open_dialog() {
        let mut empty = App::initial();
        empty.lists = Some(ListManager::new());

        for mut app in [app_with_two_lists(), empty] {
            let first = app.update(Message::ImportRequested);
            let second = app.update(Message::ImportRequested);

            assert_eq!(first.units(), 1);
            assert_eq!(second.units(), 0);
            assert!(matches!(app.file_dialog, Some(FileDialog::Import)));
        }
    }

    #[test]
    fn no_import_starts_without_lists() {
        let mut app = App::initial();

        let task = app.update(Message::ImportRequested);

        assert_eq!(task.units(), 0);
        assert!(app.file_dialog.is_none());
    }

    #[test]
    fn an_open_file_dialog_blocks_the_other_transfer() {
        let mut importing = app_with_two_lists();
        let _ = importing.update(Message::ImportRequested);
        let mut exporting = app_with_two_lists();
        let _ = exporting.update(Message::ExportAllRequested);

        for message in [Message::ExportAllRequested, Message::ExportListRequested(0)] {
            let case = format!("{message:?}");

            let task = importing.update(message);

            assert_eq!(task.units(), 0, "{case}");
            assert!(
                matches!(importing.file_dialog, Some(FileDialog::Import)),
                "{case}"
            );
        }

        let task = exporting.update(Message::ImportRequested);

        assert_eq!(task.units(), 0);
        assert_eq!(lists_to_export(&exporting), Some(vec![(0, "A"), (1, "B")]));
    }

    #[test]
    fn a_cancelled_open_dialog_shows_no_error_and_another_can_open() {
        let mut app = app_with_two_lists();
        let _ = app.update(Message::ImportRequested);

        let task = app.update(Message::ImportPathChosen(None));

        assert_eq!(task.units(), 0);
        assert!(app.file_dialog.is_none());
        assert!(app.current_error.is_none());
        assert_eq!(app.update(Message::ImportRequested).units(), 1);
    }

    #[test]
    fn a_chosen_path_starts_the_read_and_forgets_the_dialog() {
        let mut app = app_with_two_lists();
        let _ = app.update(Message::ImportRequested);
        let path = Some(PathBuf::from("import.json"));

        let task = app.update(Message::ImportPathChosen(path));

        assert_eq!(task.units(), 1);
        assert!(app.file_dialog.is_none());
        assert!(!app.dirty);
    }

    #[test]
    fn a_successful_import_adds_the_lists_and_starts_the_autosave() {
        let mut app = app_with_two_lists();
        let _ = app.update(Message::ListSelected(1));
        let _ = app.update(Message::CreateListRequested);

        let task = app.update(Message::ImportRead(Ok(imported_lists(&["C", "D"]))));

        assert_eq!(task.units(), 0);
        assert!(app.pending_import.is_none());
        assert_eq!(list_names(&app), ["A", "B", "C", "D"]);
        assert!(app.dirty);
        assert!(app.autosave.number().is_some());
        assert!(app.current_error.is_none());
        assert!(matches!(app.current_screen, Screen::List));
        assert_eq!(app.selected_list, Some(1));
        assert!(app.list_form.is_some());
    }

    #[test]
    fn a_taken_name_asks_and_changes_nothing() {
        let app = app_with_an_import_question();

        assert!(app.pending_import.is_some());
        assert_eq!(list_names(&app), ["A", "B"]);
        assert!(!app.dirty);
        assert!(app.autosave.number().is_none());
    }

    #[test]
    fn cancelling_the_question_imports_nothing() {
        let mut app = app_with_an_import_question();

        let task = app.update(Message::ImportCancelled);

        assert_eq!(task.units(), 0);
        assert!(app.pending_import.is_none());
        assert_eq!(list_names(&app), ["A", "B"]);
        assert!(!app.dirty);
        assert!(app.autosave.number().is_none());
        assert_eq!(app.update(Message::ImportRequested).units(), 1);
    }

    #[test]
    fn keeping_both_adds_the_imported_list_with_a_number() {
        let mut app = app_with_an_import_question();

        let _ = app.update(Message::ImportKeepBothChosen);

        assert!(app.pending_import.is_none());
        assert_eq!(list_names(&app), ["A", "B", "A (2)"]);
        assert!(app.dirty);
        assert!(app.autosave.number().is_some());
    }

    #[test]
    fn replacing_changes_the_content_of_the_list_and_keeps_its_id() {
        let mut newer = ListManager::new();
        let list_id = newer.add("A").unwrap();
        let list = newer.get_mut_by_id(list_id).unwrap();
        let column_id = list.add_column("New").unwrap();
        let mut app = app_with_two_lists();
        let _ = app.update(Message::ListSelected(list_id));
        let _ = app.update(Message::ImportRead(Ok(imported_from(&newer))));

        let _ = app.update(Message::ImportReplaceChosen);

        assert!(app.pending_import.is_none());
        assert_eq!(list_names(&app), ["A", "B"]);
        let replaced = app.lists.as_ref().unwrap().get_by_id(list_id).unwrap();
        let column = replaced.get_column_by_id(column_id).unwrap();
        assert_eq!(column.get_name(), "New");
        assert_eq!(app.selected_list, Some(list_id));
        assert!(matches!(app.current_screen, Screen::List));
        assert!(app.dirty);
        assert!(app.autosave.number().is_some());
    }

    #[test]
    fn a_second_answer_does_nothing() {
        let answers = [Message::ImportReplaceChosen, Message::ImportKeepBothChosen];

        for first in &answers {
            for second in &answers {
                let case = format!("{first:?}, {second:?}");
                let mut app = app_with_an_import_question();
                let _ = app.update(first.clone());
                let names = list_names(&app).join(", ");
                let _ = app.update(Message::CreateListRequested);
                app.dirty = false;
                app.autosave.stop();

                let task = app.update(second.clone());

                assert_eq!(task.units(), 0, "{case}");
                assert_eq!(list_names(&app).join(", "), names, "{case}");
                assert!(app.list_form.is_some(), "{case}");
                assert!(!app.dirty, "{case}");
                assert!(app.autosave.number().is_none(), "{case}");
            }
        }
    }

    #[test]
    fn only_replace_closes_what_holds_ids_of_the_old_content() {
        let cases = [
            (Message::ImportReplaceChosen, false),
            (Message::ImportKeepBothChosen, true),
        ];

        for (answer, stays_open) in cases {
            let case = format!("{answer:?}");
            let (mut app, list_id, column_id, card_id) = app_with_a_card(WorkingMode::Normal);
            open_everything(&mut app, list_id, column_id, card_id);
            let _ = app.update(Message::ImportRead(Ok(imported_lists(&["List"]))));

            let _ = app.update(answer);

            assert_eq!(open_forms_and_drag(&app), [stays_open; 6], "{case}");
            assert_eq!(app.context_menu.is_some(), stays_open, "{case}");
            assert_eq!(app.pending_action.is_some(), stays_open, "{case}");
        }
    }

    #[test]
    fn leaving_the_list_closes_the_forms_and_the_drag() {
        let (_, list_id, ..) = app_with_a_card(WorkingMode::Normal);
        let messages = [
            Message::HomeOpened,
            Message::SettingsOpened,
            Message::ListSelected(list_id),
        ];

        for message in messages {
            let case = format!("{message:?}");
            let (mut app, list_id, column_id, card_id) = app_with_a_card(WorkingMode::Normal);
            open_everything(&mut app, list_id, column_id, card_id);
            assert_eq!(open_forms_and_drag(&app), [true; 6], "{case}");

            let _ = app.update(message);

            assert_eq!(open_forms_and_drag(&app), [false; 6], "{case}");
            assert!(app.context_menu.is_some(), "{case}");
            assert!(app.pending_action.is_some(), "{case}");
        }
    }

    #[test]
    fn no_import_starts_before_the_earlier_one_ends() {
        let mut app = app_with_two_lists();
        let _ = app.update(Message::ImportRequested);
        let path = Some(PathBuf::from("import.json"));
        let _ = app.update(Message::ImportPathChosen(path));

        let while_reading = app.update(Message::ImportRequested);
        let _ = app.update(Message::ImportRead(Ok(imported_lists(&["A"]))));
        let while_asking = app.update(Message::ImportRequested);

        assert_eq!(while_reading.units(), 0);
        assert_eq!(while_asking.units(), 0);
        assert!(app.file_dialog.is_none());
        // An export does not wait for the import.
        assert_eq!(app.update(Message::ExportAllRequested).units(), 1);
    }

    #[test]
    fn another_import_starts_after_the_earlier_one_ends() {
        let read = |name| Message::ImportRead(Ok(imported_lists(&[name])));
        let error = Arc::new(TransferError::ListIdLimitReached);
        let endings = [
            vec![Message::ImportRead(Err(error))],
            vec![read("C")],
            vec![read("A"), Message::ImportCancelled],
            vec![read("A"), Message::ImportReplaceChosen],
            vec![read("A"), Message::ImportKeepBothChosen],
        ];

        for ending in endings {
            let case = format!("{ending:?}");
            let mut app = app_with_two_lists();
            let _ = app.update(Message::ImportRequested);
            let path = Some(PathBuf::from("import.json"));
            let _ = app.update(Message::ImportPathChosen(path));

            for message in ending {
                let _ = app.update(message);
            }

            assert_eq!(app.update(Message::ImportRequested).units(), 1, "{case}");
        }
    }

    #[test]
    fn a_failed_merge_after_an_answer_opens_the_dialog_and_changes_nothing() {
        for answer in [Message::ImportReplaceChosen, Message::ImportKeepBothChosen] {
            let case = format!("{answer:?}");
            // The only list takes the last ID, and `B` needs a new one.
            let mut lists: ListManager =
                serde_json::from_str(r#"{"lists":{},"next_id":65535}"#).unwrap();
            lists.add("A").unwrap();
            let mut app = App::initial();
            app.lists = Some(lists);
            let _ = app.update(Message::ImportRead(Ok(imported_lists(&["A", "B"]))));

            let _ = app.update(answer);

            assert!(shows_import_dialog(&app), "{case}");
            assert!(app.pending_import.is_none(), "{case}");
            assert_eq!(list_names(&app), ["A"], "{case}");
            assert!(!app.dirty, "{case}");
            assert!(app.autosave.number().is_none(), "{case}");
        }
    }

    #[test]
    fn a_failed_read_opens_its_dialog_and_changes_nothing() {
        // "Retry" is not in the dialog, so its message only closes it.
        for close in [Message::ErrorDismissed, Message::ErrorRetryRequested] {
            let case = format!("{close:?}");
            let mut app = app_with_two_lists();
            let error = Arc::new(TransferError::NoLists {
                path: PathBuf::from("import.json"),
            });

            let _ = app.update(Message::ImportRead(Err(error)));

            assert!(shows_import_dialog(&app), "{case}");
            assert_eq!(list_names(&app), ["A", "B"], "{case}");
            assert!(!app.dirty, "{case}");
            assert!(app.autosave.number().is_none(), "{case}");

            let task = app.update(close);

            assert_eq!(task.units(), 0, "{case}");
            assert!(app.current_error.is_none(), "{case}");
        }
    }

    #[test]
    fn a_failed_merge_opens_the_same_dialog_and_changes_nothing() {
        // The only list takes the last ID.
        let mut lists: ListManager =
            serde_json::from_str(r#"{"lists":{},"next_id":65535}"#).unwrap();
        lists.add("A").unwrap();
        let mut app = App::initial();
        app.lists = Some(lists);

        let _ = app.update(Message::ImportRead(Ok(imported_lists(&["B"]))));

        assert!(shows_import_dialog(&app));
        assert_eq!(list_names(&app), ["A"]);
        assert!(!app.dirty);
        assert!(app.autosave.number().is_none());

        let _ = app.update(Message::ErrorDismissed);

        assert!(app.current_error.is_none());
    }

    #[test]
    fn read_only_starts_no_import() {
        let mut app = app_with_two_lists();
        app.mode = WorkingMode::ReadOnly;

        let task = app.update(Message::ImportRequested);

        assert_eq!(task.units(), 0);
        assert!(app.file_dialog.is_none());
    }

    /// The IDs of the properties of [`app_with_every_property`].
    struct PropertyIds {
        text: u16,
        number: u16,
        date: u16,
        priority: u16,
        checkbox: u16,
        choice: u16,
    }

    /// As [`app_with_a_card`] in normal mode, with one property of each type in
    /// the list and none filled in. The choice has the options `Open` (ID 0)
    /// and `Done` (ID 1).
    fn app_with_every_property() -> (App, u16, u8, u16, PropertyIds) {
        let (mut app, list_id, column_id, card_id) = app_with_a_card(WorkingMode::Normal);
        let lists = app.lists.as_mut().unwrap();
        let list = lists.get_mut_by_id(list_id).unwrap();
        let options = ["Open", "Done"].map(|name| OptionDraft {
            id: None,
            name: name.to_owned(),
        });
        let mut add = |name: &str, kind: PropertyKind| {
            let drafts: &[OptionDraft] = if kind == PropertyKind::Choice {
                &options
            } else {
                &[]
            };
            list.add_property(name, kind, drafts).unwrap()
        };
        let ids = PropertyIds {
            text: add("Notes", PropertyKind::Text),
            number: add("Estimate", PropertyKind::Number),
            date: add("Deadline", PropertyKind::Date),
            priority: add("Priority", PropertyKind::Priority),
            checkbox: add("Paid", PropertyKind::Bool),
            choice: add("Status", PropertyKind::Choice),
        };

        (app, list_id, column_id, card_id, ids)
    }

    /// The value of a date property for `YYYY-MM-DD`.
    fn date_value(input: &str) -> PropertyValue {
        PropertyValue::parse(PropertyKind::Date, input)
            .unwrap()
            .unwrap()
    }

    /// Types `text` into the field of the property in the card dialog.
    fn type_value(app: &mut App, property_id: u16, text: &str) {
        let value = FieldValue::Text(text.to_owned());
        let _ = app.update(Message::CardPropertyChanged(property_id, value));
    }

    /// The field of the property in the open card dialog.
    fn card_field(app: &App, property_id: u16) -> &PropertyField {
        &app.card_form.as_ref().unwrap().fields[&property_id]
    }

    /// The cards of the only column of the list `list_id`.
    fn cards_of_list(app: &App, list_id: u16) -> Vec<&Card> {
        let list = app.lists.as_ref().unwrap().get_by_id(list_id).unwrap();

        list.get_all_columns()[0].get_all_cards()
    }

    #[test]
    fn creating_a_card_saves_its_values() {
        let (mut app, list_id, column_id, _, ids) = app_with_every_property();
        let _ = app.update(Message::CreateCardRequested(list_id, column_id));
        let _ = app.update(Message::CardNameChanged("New".to_owned()));
        type_value(&mut app, ids.text, "  A note  ");
        type_value(&mut app, ids.number, "-3");
        type_value(&mut app, ids.date, "2026-12-31");
        for (id, value) in [
            (ids.priority, FieldValue::Priority(Some(Priority::High))),
            (ids.checkbox, FieldValue::Checked(true)),
            (ids.choice, FieldValue::Choice(Some(1))),
        ] {
            let _ = app.update(Message::CardPropertyChanged(id, value));
        }

        let _ = app.update(Message::CardFormSubmitted);

        assert!(app.card_form.is_none());
        assert!(app.dirty);
        let card = cards_of_list(&app, list_id)[1];
        let expected = [
            (ids.text, PropertyValue::Text("A note".to_owned())),
            (ids.number, PropertyValue::Number(-3)),
            (ids.date, date_value("2026-12-31")),
            (ids.priority, PropertyValue::Priority(Priority::High)),
            (ids.checkbox, PropertyValue::Bool(true)),
            (ids.choice, PropertyValue::Choice(1)),
        ];
        for (id, value) in expected {
            assert_eq!(card.get_value(id), Some(&value));
        }
    }

    #[test]
    fn empty_fields_clear_the_values_of_the_edited_card() {
        let (mut app, list_id, column_id, card_id, ids) = app_with_every_property();
        let lists = app.lists.as_mut().unwrap();
        let list = lists.get_mut_by_id(list_id).unwrap();
        let values = [
            (ids.text, PropertyValue::Text("A note".to_owned())),
            (ids.number, PropertyValue::Number(3)),
            (ids.date, date_value("2026-12-31")),
            (ids.priority, PropertyValue::Priority(Priority::Low)),
            (ids.checkbox, PropertyValue::Bool(true)),
            (ids.choice, PropertyValue::Choice(0)),
        ];
        for (id, value) in values {
            list.set_card_value(column_id, card_id, id, Some(value))
                .unwrap();
        }

        let _ = app.update(Message::EditCardRequested(list_id, column_id, card_id));

        let filled = [
            (ids.text, FieldValue::Text("A note".to_owned())),
            (ids.number, FieldValue::Text("3".to_owned())),
            (ids.date, FieldValue::Text("2026-12-31".to_owned())),
            (ids.priority, FieldValue::Priority(Some(Priority::Low))),
            (ids.checkbox, FieldValue::Checked(true)),
            (ids.choice, FieldValue::Choice(Some(0))),
        ];
        for (id, value) in filled {
            assert_eq!(card_field(&app, id).value, value);
        }

        for id in [ids.text, ids.number, ids.date] {
            type_value(&mut app, id, "  ");
        }
        for (id, value) in [
            (ids.priority, FieldValue::Priority(None)),
            (ids.checkbox, FieldValue::Checked(false)),
            (ids.choice, FieldValue::Choice(None)),
        ] {
            let _ = app.update(Message::CardPropertyChanged(id, value));
        }
        let _ = app.update(Message::CardFormSubmitted);

        assert!(app.card_form.is_none());
        let card = cards_of_list(&app, list_id)[0];
        for id in [
            ids.text,
            ids.number,
            ids.date,
            ids.priority,
            ids.checkbox,
            ids.choice,
        ] {
            assert_eq!(card.get_value(id), None, "{id}");
        }
    }

    #[test]
    fn a_wrong_date_creates_no_card_until_it_is_fixed() {
        let (mut app, list_id, column_id, _, ids) = app_with_every_property();
        let _ = app.update(Message::CreateCardRequested(list_id, column_id));
        let _ = app.update(Message::CardNameChanged("New".to_owned()));
        type_value(&mut app, ids.date, "2026-02-30");

        let _ = app.update(Message::CardFormSubmitted);

        assert_eq!(
            card_field(&app, ids.date)
                .error
                .as_ref()
                .and_then(value_error_text),
            Some("Use the format YYYY-MM-DD")
        );
        assert_eq!(cards_of_list(&app, list_id).len(), 1);
        assert!(!app.dirty);

        type_value(&mut app, ids.date, "2026-02-28");
        assert!(card_field(&app, ids.date).error.is_none());
        let _ = app.update(Message::CardFormSubmitted);

        assert!(app.card_form.is_none());
        let cards = cards_of_list(&app, list_id);
        assert_eq!(cards.len(), 2);
        assert_eq!(
            cards[1].get_value(ids.date),
            Some(&date_value("2026-02-28"))
        );
    }

    #[test]
    fn a_wrong_number_leaves_the_edited_card_unchanged() {
        let (mut app, list_id, column_id, card_id, ids) = app_with_every_property();
        let _ = app.update(Message::EditCardRequested(list_id, column_id, card_id));
        let _ = app.update(Message::CardNameChanged("Renamed".to_owned()));
        type_value(&mut app, ids.text, "A note");
        type_value(&mut app, ids.number, "2.5");
        type_value(&mut app, ids.date, "31.12.2026");

        let _ = app.update(Message::CardFormSubmitted);

        // Every wrong field has its message, the others have none.
        assert_eq!(
            card_field(&app, ids.number)
                .error
                .as_ref()
                .and_then(value_error_text),
            Some("Enter a whole number")
        );
        assert!(card_field(&app, ids.date).error.is_some());
        assert!(card_field(&app, ids.text).error.is_none());
        let card = cards_of_list(&app, list_id)[0];
        assert_eq!(card.get_name(), "Card");
        assert_eq!(card.get_value(ids.text), None);
        assert!(!app.dirty);
    }

    #[test]
    fn a_value_that_fits_no_entry_leaves_the_field_empty() {
        let (app, list_id, _, _, ids) = app_with_every_property();
        let list = app.lists.as_ref().unwrap().get_by_id(list_id).unwrap();
        let cases = [
            (
                ids.choice,
                PropertyValue::Choice(9),
                FieldValue::Choice(None),
            ),
            (
                ids.priority,
                PropertyValue::Choice(0),
                FieldValue::Priority(None),
            ),
            (
                ids.number,
                PropertyValue::Text("3".to_owned()),
                FieldValue::Text(String::new()),
            ),
            (
                ids.checkbox,
                PropertyValue::Number(1),
                FieldValue::Checked(false),
            ),
        ];

        for (id, value, expected) in cases {
            let property = list.get_property_by_id(id).unwrap();

            assert_eq!(FieldValue::new(property, Some(&value)), expected, "{id}");
        }
    }
}
