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

use crate::overlays::{context_menu, list_name};
use crate::screens::{home, settings, sidebar_layout};
use crate::style::{self, ThemeId};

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
    CreateListRequested,
    RenameListRequested(u16),
    ListNameChanged(String),
    ListFormSubmitted,
    ListFormCancelled,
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

pub(crate) enum ListFormMode {
    Create,
    /// Holds the ID of the renamed list.
    Rename(u16),
}

pub(crate) struct ListForm {
    pub(crate) mode: ListFormMode,
    pub(crate) name: String,
}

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
    list_form: Option<ListForm>,
    cursor_position: Point,
    list_menu: Option<ListMenu>,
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
                cursor_position: Point::ORIGIN,
                list_menu: None,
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

    /// The current screen with the open menu and the list name dialog over it.
    fn window_content<'a>(&'a self, lists: &'a ListManager) -> Element<'a, Message> {
        let palette = self.theme.palette();

        let screen = match self.current_screen {
            Screen::Welcome => text("todify").into(),
            Screen::Home => home::view(palette, lists),
            Screen::List => sidebar_layout(
                palette,
                lists,
                self.selected_list,
                space().width(Length::Fill).height(Length::Fill),
            ),
            Screen::Settings => settings::view(palette),
        };

        // The stack is there without a menu too: a different root widget would
        // reset the state of the screen, such as the scroll of the sidebar.
        let mut layers = stack![screen].width(Length::Fill).height(Length::Fill);

        if let Some(menu) = &self.list_menu {
            layers = layers.push(context_menu::view(
                palette,
                [("Rename", Message::RenameListRequested(menu.list_id))],
                menu.position,
                Message::ListMenuClosed,
            ));
        }

        // The dialog is the last layer, so it covers the menu too.
        if let Some(form) = &self.list_form {
            layers = layers.push(list_name::view(palette, form));
        }

        mouse_area(layers).on_move(Message::CursorMoved).into()
    }

    fn request_list_rename(&mut self, list_id: u16) -> Task<Message> {
        self.list_menu = None;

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
