// Copyright (c) 2026 naxemis
// AGPL 3.0

use iced::{Element, Point, Task};
use std::path::PathBuf;
use std::sync::Arc;
use todify_core::errors::storage_error::StorageError;
use todify_core::helpers::load_outcome::LoadOutcome;
use todify_core::helpers::local_storage::LocalStorage;
use todify_core::managers::list_manager::ListManager;

use crate::style::ThemeId;

#[allow(dead_code)]
#[derive(Debug, Clone)]
pub enum Message {
    ListsLoaded(Result<LoadOutcome, Arc<StorageError>>),
    StartupSnapshotSaved(Result<(), Arc<StorageError>>),
    HomeOpened,
    SettingsOpened,
    ListSelected(u16),
    CursorMoved(Point),
    ListMenuOpened(u16),
    ListMenuClosed,
    // todo(app/message): Add form messages: CreateListRequested, RenameListRequested (list ID), ListNameChanged (text), ListFormSubmitted, ListFormCancelled. (#11)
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

// todo(app/form): Add a type for the list form: its mode (create, or rename with a list ID) and the typed name. The home screen reads it, so the fields must be visible outside this file. (#6)
// The menu view does not exist yet, so nothing reads the fields.
#[allow(dead_code)]
pub(crate) struct ListMenu {
    pub(crate) list_id: u16,
    pub(crate) position: Point,
}

#[allow(dead_code)]
pub struct App {
    local_storage: Arc<LocalStorage>,
    current_screen: Screen,
    lists: Option<ListManager>,
    warnings: Vec<Warning>,
    current_error: Option<Error>,
    selected_list: Option<u16>,
    theme: ThemeId,
    cursor_position: Point,
    list_menu: Option<ListMenu>,
    // todo(app): Add fields for the selected list ID, theme, list form, cursor position and open list menu. The selected list, form and menu are optional. (#8)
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
                cursor_position: Point::ORIGIN,
                list_menu: None,
                // todo(app): Set the initial values: default theme, cursor at the origin, the rest empty. (#9)
            },
            load_lists_task,
        )
    }

    pub fn update(&mut self, message: Message) -> Task<Message> {
        // todo(app/update): HomeOpened shows Home and clears the selected list and the form. (#13)
        // todo(app/update): SettingsOpened shows Settings and closes the form. (#14)
        // todo(app/update): ListSelected stores the list ID, shows List and closes the form. (#15)
        // todo(app/update): CreateListRequested shows Home with an empty form. (#18)
        // todo(app/update): RenameListRequested closes the menu and shows Home with the current list name in the form. If the list does not exist, only close the menu. (#19)
        // todo(app/update): ListNameChanged replaces the name in the form. ListFormCancelled closes the form. (#20)
        // todo(app/update): ListFormSubmitted adds or renames a list. Close the form on success and keep it open on an error. Do nothing without lists or a form. (#21)
        // todo(app/update): Once the views exist, focus the name field after CreateListRequested and RenameListRequested. (#25)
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
                Task::none()
            }
            Message::SettingsOpened => {
                self.current_screen = Screen::Settings;
                Task::none()
            }
            Message::ListSelected(list_id) => {
                self.selected_list = Some(list_id);
                self.current_screen = Screen::List;
                Task::none()
            }
            Message::CursorMoved(position) => {
                self.cursor_position = position;
                Task::none()
            }
            Message::ListMenuOpened(list_id) => {
                self.list_menu = Some(ListMenu {
                    list_id,
                    position: self.cursor_position,
                });
                Task::none()
            }
            Message::ListMenuClosed => {
                self.list_menu = None;
                Task::none()
            }
        }
    }

    pub fn view(&self) -> Element<'_, Message> {
        // todo(app/view): Once the views exist, show the view of the current screen. List shows the sidebar layout with empty content, Welcome keeps the text. (#22)
        // todo(app/view): Wrap everything in a full-size container with style::container::window. While lists are None, show only this container. (#23)
        // todo(app/view): Stack the open menu with a Rename item on top of the screen, and emit CursorMoved from a mouse_area around the whole window. (#24)
        iced::widget::text("todify").into()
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
