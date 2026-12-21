// Copyright (c) 2026 naxemis
// AGPL 3.0

use iced::widget::{container, mouse_area, operation, space, stack, text};
use iced::{Element, Length, Point, Task};
use std::path::PathBuf;
use std::sync::Arc;
use todify_core::errors::storage_error::StorageError;
use todify_core::helpers::load_outcome::LoadOutcome;
use todify_core::helpers::local_storage::LocalStorage;
use todify_core::managers::list_manager::ListManager;

use crate::overlays::{confirm, context_menu, list_name};
use crate::screens::{home, list, settings};
use crate::style::{self, ThemeId};

#[derive(Debug, Clone)]
pub enum Message {
    /// The lists were read from disk at startup.
    ListsLoaded(Result<LoadOutcome, Arc<StorageError>>),
    /// The startup snapshot of the loaded lists was written.
    StartupSnapshotSaved(Result<(), Arc<StorageError>>),
    /// The user went to Home; this clears the selected list.
    HomeOpened,
    /// The user opened Settings.
    SettingsOpened,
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
    /// The user clicked "Add column"; holds the list ID.
    // todo(app): Remove the allow in feat/gui-columns stage 4.
    #[allow(dead_code)]
    CreateColumnRequested(u16),
    /// The user right-clicked a column name; holds the list ID first and the
    /// column ID second.
    // todo(app): Remove the allow in feat/gui-columns stage 4.
    #[allow(dead_code)]
    ColumnMenuOpened(u16, u8),
    /// The user chose "Rename" in the column context menu; holds the list ID
    /// first and the column ID second.
    // todo(app): Remove the allow in feat/gui-columns stage 4.
    #[allow(dead_code)]
    RenameColumnRequested(u16, u8),
    /// The text in the column name field changed; holds the whole text.
    // todo(app): Remove the allow in feat/gui-columns stage 4.
    #[allow(dead_code)]
    ColumnNameChanged(String),
    /// The user confirmed the column name dialog, with its button or Enter.
    // todo(app): Remove the allow in feat/gui-columns stage 4.
    #[allow(dead_code)]
    ColumnFormSubmitted,
    /// The user closed the column name dialog without saving.
    // todo(app): Remove the allow in feat/gui-columns stage 4.
    #[allow(dead_code)]
    ColumnFormCancelled,
    /// The user chose "Delete" in the column context menu; holds the list ID
    /// first and the column ID second.
    // todo(app): Remove the allow in feat/gui-columns stage 4.
    #[allow(dead_code)]
    DeleteColumnRequested(u16, u8),
    /// The user confirmed the confirm dialog.
    PendingActionConfirmed,
    /// The user closed the confirm dialog without confirming.
    PendingActionCancelled,
}

#[allow(dead_code)]
pub enum Screen {
    Welcome,
    Home,
    List,
    Settings,
}

#[allow(dead_code)]
enum Warning {
    ListsRecovered(PathBuf),
    StartupSnapshotFailed(Arc<StorageError>),
}

#[allow(dead_code)]
enum Error {
    ListsLoadFailed(Arc<StorageError>),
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
    // todo(app): Remove the allow in feat/gui-columns stage 4.
    #[allow(dead_code)]
    Create(u16),
    /// Holds the list ID first and the ID of the renamed column second.
    // todo(app): Remove the allow in feat/gui-columns stage 4.
    #[allow(dead_code)]
    Rename(u16, u8),
}

/// The state of the open column name dialog.
// todo(app): Remove the allow in feat/gui-columns stage 4.
#[allow(dead_code)]
pub(crate) struct ColumnForm {
    /// Whether the dialog creates a column or renames one.
    pub(crate) mode: ColumnFormMode,
    /// The text in the field, not yet saved to the lists.
    pub(crate) name: String,
}

/// What the context menu acts on.
pub(crate) enum MenuTarget {
    /// Holds the ID of the list.
    List(u16),
    /// Holds the ID of the column and of its list, because column IDs are
    /// unique only within a list.
    // todo(app): Remove the allow in feat/gui-columns stage 4.
    #[allow(dead_code)]
    Column { list_id: u16, column_id: u8 },
    // todo(app): A Card target comes with feat/gui-cards.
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
pub(crate) enum PendingAction {
    /// Holds the ID of the list to delete.
    DeleteList(u16),
    /// Holds the ID of the column to delete and of its list.
    // todo(app): Remove the allow in feat/gui-columns stage 4.
    #[allow(dead_code)]
    DeleteColumn { list_id: u16, column_id: u8 },
    // todo(app): A DeleteCard action comes with feat/gui-cards.
}

#[allow(dead_code)]
pub struct App {
    local_storage: Arc<LocalStorage>,
    current_screen: Screen,
    lists: Option<ListManager>,
    warnings: Vec<Warning>,
    current_error: Option<Error>,
    /// The ID of the list shown on the List screen. It lives here, not in
    /// `Screen::List`, so it survives going to another screen and back.
    selected_list: Option<u16>,
    /// The color theme of the whole window.
    theme: ThemeId,
    /// The list name dialog, when it is open.
    list_form: Option<ListForm>,
    /// The column name dialog, when it is open.
    column_form: Option<ColumnForm>,
    /// The last known cursor position in the window, kept to place the
    /// context menu.
    cursor_position: Point,
    /// The context menu, when it is open.
    context_menu: Option<ContextMenu>,
    /// The action waiting for confirmation, when the confirm dialog is open.
    pending_action: Option<PendingAction>,
}

impl App {
    pub fn new() -> (Self, Task<Message>) {
        let local_storage = Arc::new(LocalStorage::new().unwrap());

        let for_load_lists_task = Arc::clone(&local_storage);
        let load_lists_task = Task::perform(
            async move { for_load_lists_task.load_lists().map_err(Arc::new) },
            Message::ListsLoaded,
        );

        (
            Self {
                local_storage,
                current_screen: Screen::Home,
                lists: None,
                warnings: Vec::new(),
                current_error: None,
                selected_list: None,
                theme: ThemeId::default(),
                list_form: None,
                column_form: None,
                cursor_position: Point::ORIGIN,
                context_menu: None,
                pending_action: None,
            },
            load_lists_task,
        )
    }

    pub fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::ListsLoaded(Ok(load_outcome)) => match load_outcome {
                LoadOutcome::Loaded(manager) => {
                    let manager_clone = manager.clone();
                    self.lists = Some(manager);
                    self.startup_snapshot_task(manager_clone)
                }
                LoadOutcome::Recovered(manager, path) => {
                    let manager_clone = manager.clone();
                    self.lists = Some(manager);
                    self.warnings.push(Warning::ListsRecovered(path));
                    self.startup_snapshot_task(manager_clone)
                }
                LoadOutcome::Missing => {
                    self.lists = Some(ListManager::new());
                    Task::none()
                }
            },
            Message::ListsLoaded(Err(error)) => {
                let from_arc = Error::ListsLoadFailed(error);
                let to_option = Some(from_arc);

                self.current_error = to_option;

                Task::none()
            }
            Message::StartupSnapshotSaved(Ok(())) => Task::none(),
            Message::StartupSnapshotSaved(Err(error)) => {
                self.warnings.push(Warning::StartupSnapshotFailed(error));
                Task::none()
            }
            Message::HomeOpened => {
                self.current_screen = Screen::Home;
                self.selected_list = None;
                self.list_form = None;
                Task::none()
            }
            Message::SettingsOpened => {
                self.current_screen = Screen::Settings;
                self.list_form = None;
                Task::none()
            }
            Message::ListSelected(list_id) => {
                self.selected_list = Some(list_id);
                self.current_screen = Screen::List;
                self.list_form = None;
                Task::none()
            }
            Message::CursorMoved(position) => {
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
            // todo(app): Handled in feat/gui-columns stage 4.
            Message::CreateColumnRequested(..)
            | Message::ColumnMenuOpened(..)
            | Message::RenameColumnRequested(..)
            | Message::ColumnNameChanged(..)
            | Message::ColumnFormSubmitted
            | Message::ColumnFormCancelled
            | Message::DeleteColumnRequested(..) => Task::none(),
            Message::PendingActionConfirmed => {
                self.confirm_pending_action();
                Task::none()
            }
            Message::PendingActionCancelled => {
                self.pending_action = None;
                Task::none()
            }
        }
    }

    pub fn view(&self) -> Element<'_, Message> {
        let palette = self.theme.palette();

        let content: Element<'_, Message> = match &self.lists {
            Some(lists) => self.window_content(lists),
            None => space().into(),
        };

        container(content)
            .width(Length::Fill)
            .height(Length::Fill)
            .style(move |_theme| style::container::window(palette))
            .into()
    }

    /// The current screen with the open menu and dialogs over it.
    fn window_content<'a>(&'a self, lists: &'a ListManager) -> Element<'a, Message> {
        let palette = self.theme.palette();

        let screen = match self.current_screen {
            Screen::Welcome => text("todify").into(),
            Screen::Home => home::view(palette, lists),
            Screen::List => list::view(palette, lists, self.selected_list),
            Screen::Settings => settings::view(palette),
        };

        // The stack is there without a menu too: a different root widget would
        // reset the state of the screen, such as the scroll of the sidebar.
        let mut layers = stack![screen].width(Length::Fill).height(Length::Fill);

        if let Some(menu) = &self.context_menu {
            let items = match menu.target {
                MenuTarget::List(list_id) => [
                    (
                        "Rename",
                        context_menu::ItemKind::Normal,
                        Message::RenameListRequested(list_id),
                    ),
                    (
                        "Delete",
                        context_menu::ItemKind::Danger,
                        Message::DeleteListRequested(list_id),
                    ),
                ],
                MenuTarget::Column { list_id, column_id } => [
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
            };

            layers = layers.push(context_menu::view(
                palette,
                items,
                menu.position,
                Message::ContextMenuClosed,
            ));
        }

        // The dialog is above the menu, so it covers the menu too.
        if let Some(form) = &self.list_form {
            layers = layers.push(list_name::view(palette, form));
        }

        // The confirm dialog is the last layer: it asks about an action that
        // cannot be undone, so nothing may cover it or take clicks past it.
        if let Some(PendingAction::DeleteList(list_id)) = self.pending_action
            && let Some(list) = lists.get_by_id(list_id)
        {
            let message = format!(
                "“{}” and all its cards will be deleted. This cannot be undone.",
                list.get_name()
            );

            layers = layers.push(confirm::view(
                palette,
                "Delete list?",
                message,
                "Delete",
                true,
                Message::PendingActionConfirmed,
                Message::PendingActionCancelled,
            ));
        }

        mouse_area(layers).on_move(Message::CursorMoved).into()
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
            self.list_form = None;
        }
    }

    /// Runs the action that the confirm dialog approved and closes the dialog.
    /// Does nothing more when the list of the action does not exist.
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
                // todo(app/save): Mark App dirty here.
                // Full Release (app/mode): skip in read-only mode.
                if lists.remove(list_id).is_some() && self.selected_list == Some(list_id) {
                    self.selected_list = None;
                }
            }
            PendingAction::DeleteColumn { .. } => {
                // todo(app): Handled in feat/gui-columns stage 4.
            }
        }
    }

    fn startup_snapshot_task(&self, list_manager: ListManager) -> Task<Message> {
        let storage_clone = Arc::clone(&self.local_storage);

        Task::perform(
            async move {
                storage_clone
                    .save_startup_snapshot(&list_manager)
                    .map_err(Arc::new)
            },
            Message::StartupSnapshotSaved,
        )
    }
}
