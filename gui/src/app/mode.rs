// Copyright (c) 2026 naxemis
// AGPL 3.0

use super::Message;

/// What the window may do with the lists. Read-only mode ends when a refresh of
/// the lists gets the lock and can take them over; the window never goes back to
/// it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum WorkingMode {
    /// The lists can change and are saved.
    Normal,
    /// Another instance held the lock and this window does not hold it yet: the
    /// lists can only be looked at, so the user may change nothing in memory and
    /// nothing may be written to the lists files.
    ReadOnly,
}

impl WorkingMode {
    /// Whether the mode lets `message` through to the update of the app.
    pub(super) fn allows(self, message: &Message) -> bool {
        match self {
            WorkingMode::Normal => true,
            WorkingMode::ReadOnly => allowed_in_read_only(message),
        }
    }
}

/// Whether `message` can do no harm in read-only mode. Every variant is listed,
/// so a new one does not compile without a decision.
// The messages of an export pass: it changes no list and writes none of the
// lists files. So does `ListMenuOpened`, because in read-only mode the menu of
// a list holds only "Export"; the messages of its other items stay blocked.
// The messages of an import are blocked, because it adds or replaces lists.
// Only `ImportCancelled` passes, like the other cancellations.
// `ThemeSelected` passes: read-only mode changes the theme of its window, and
// the save of the preferences checks the mode. After the window takes over the
// lock, that theme stays and is saved with the next choice.
fn allowed_in_read_only(message: &Message) -> bool {
    match message {
        // They change the lists or open a way to change them;
        // `WorkAnywayRequested` replaces them with empty ones.
        Message::ImportRequested
        | Message::ImportPathChosen(_)
        | Message::ImportRead(_)
        | Message::ImportReplaceChosen
        | Message::ImportKeepBothChosen
        | Message::ColumnMenuOpened(..)
        | Message::CardMenuOpened(..)
        | Message::CreateListRequested
        | Message::CreateColumnRequested(_)
        | Message::CreateCardRequested(..)
        | Message::RenameListRequested(_)
        | Message::RenameColumnRequested(..)
        | Message::EditCardRequested(..)
        | Message::DeleteListRequested(_)
        | Message::DeleteColumnRequested(..)
        | Message::DeleteCardRequested(..)
        | Message::PropertiesRequested(_)
        | Message::CreatePropertyRequested
        | Message::EditPropertyRequested(_)
        | Message::DeletePropertyRequested(_)
        | Message::PropertyNameChanged(_)
        | Message::PropertyKindSelected(_)
        | Message::PropertyOptionAdded
        | Message::PropertyOptionNameChanged(..)
        | Message::PropertyOptionMovedUp(_)
        | Message::PropertyOptionMovedDown(_)
        | Message::PropertyOptionRemoved(_)
        | Message::PropertyFormSubmitted
        | Message::SortRequested(_)
        | Message::SortPropertySelected(_)
        | Message::SortDirectionSelected(_)
        | Message::SortFormSubmitted
        | Message::ListNameChanged(_)
        | Message::ColumnNameChanged(_)
        | Message::CardNameChanged(_)
        | Message::CardDescriptionEdited(_)
        | Message::CardPropertyChanged(..)
        | Message::ListFormSubmitted
        | Message::ColumnFormSubmitted
        | Message::CardFormSubmitted
        | Message::PendingActionConfirmed
        | Message::ColumnDragStarted(..)
        | Message::CardDragStarted(..)
        | Message::WorkAnywayRequested => false,
        // `SaveRequested` and `AutosaveDue` pass too: the save itself checks
        // the mode, so that every way to a save is stopped in one place.
        Message::ListsLoaded(_)
        | Message::StartupSnapshotSaved(_)
        | Message::RefreshRequested
        | Message::AutoRefreshDue
        | Message::ListsRefreshed(..)
        | Message::SaveRequested
        | Message::AutosaveDue(_)
        | Message::ListsSaved(_)
        | Message::CloseRequested(_)
        | Message::ClosingCancelled
        | Message::ChangesDiscarded
        | Message::SaveAndCloseRequested
        | Message::ErrorDismissed
        | Message::ErrorRetryRequested
        | Message::ReadOnlyRequested
        | Message::ErrorDetailsToggled
        | Message::QuitRequested
        | Message::HomeOpened
        | Message::SettingsOpened
        | Message::SettingsClosed
        | Message::ThemeSelected(_)
        | Message::ListSelected(_)
        | Message::ListMenuOpened(_)
        | Message::ExportListRequested(_)
        | Message::ExportAllRequested
        | Message::ExportPathChosen(_)
        | Message::ListsExported(_)
        | Message::ImportCancelled
        | Message::CursorMoved(_)
        | Message::ContextMenuClosed
        | Message::ListFormCancelled
        | Message::ColumnFormCancelled
        | Message::CardFormCancelled
        | Message::PropertiesClosed
        | Message::PropertyFormCancelled
        | Message::SortFormCancelled
        | Message::PendingActionCancelled
        | Message::DropPlaceHovered(..)
        | Message::DropPlaceLeft
        | Message::DragReleased
        | Message::ToastDismissed
        | Message::ToastDetailsToggled
        | Message::ToastExpired(_) => true,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::FieldValue;
    use crate::style::ThemeId;
    use iced::widget::text_editor;
    use std::sync::Arc;
    use todify_core::errors::transfer_error::TransferError;
    use todify_core::helpers::load_outcome::LoadOutcome;
    use todify_core::models::card_sort::SortDirection;
    use todify_core::models::property::PropertyKind;

    /// Every message that read-only mode stops.
    fn blocked_messages() -> Vec<Message> {
        vec![
            Message::ImportRequested,
            Message::ImportPathChosen(None),
            Message::ImportRead(Err(Arc::new(TransferError::ListIdLimitReached))),
            Message::ImportReplaceChosen,
            Message::ImportKeepBothChosen,
            Message::ColumnMenuOpened(1, 1),
            Message::CardMenuOpened(1, 1, 1),
            Message::CreateListRequested,
            Message::CreateColumnRequested(1),
            Message::CreateCardRequested(1, 1),
            Message::RenameListRequested(1),
            Message::RenameColumnRequested(1, 1),
            Message::EditCardRequested(1, 1, 1),
            Message::DeleteListRequested(1),
            Message::DeleteColumnRequested(1, 1),
            Message::DeleteCardRequested(1, 1, 1),
            Message::PropertiesRequested(1),
            Message::CreatePropertyRequested,
            Message::EditPropertyRequested(1),
            Message::DeletePropertyRequested(1),
            Message::PropertyNameChanged("Name".to_owned()),
            Message::PropertyKindSelected(PropertyKind::Date),
            Message::PropertyOptionAdded,
            Message::PropertyOptionNameChanged(0, "Name".to_owned()),
            Message::PropertyOptionMovedUp(1),
            Message::PropertyOptionMovedDown(0),
            Message::PropertyOptionRemoved(0),
            Message::PropertyFormSubmitted,
            Message::SortRequested(1),
            Message::SortPropertySelected(Some(1)),
            Message::SortDirectionSelected(SortDirection::Descending),
            Message::SortFormSubmitted,
            Message::ListNameChanged("Name".to_owned()),
            Message::ColumnNameChanged("Name".to_owned()),
            Message::CardNameChanged("Name".to_owned()),
            Message::CardDescriptionEdited(text_editor::Action::SelectAll),
            Message::CardPropertyChanged(0, FieldValue::Checked(true)),
            Message::ListFormSubmitted,
            Message::ColumnFormSubmitted,
            Message::CardFormSubmitted,
            Message::PendingActionConfirmed,
            Message::ColumnDragStarted(1, 1),
            Message::CardDragStarted(1, 1, 1),
            Message::WorkAnywayRequested,
        ]
    }

    #[test]
    fn read_only_blocks_what_can_change_the_lists() {
        for message in blocked_messages() {
            assert!(!WorkingMode::ReadOnly.allows(&message), "{message:?}");
        }
    }

    #[test]
    fn normal_mode_allows_what_read_only_blocks() {
        for message in blocked_messages() {
            assert!(WorkingMode::Normal.allows(&message), "{message:?}");
        }
    }

    #[test]
    fn read_only_allows_looking_around_and_leaving() {
        let messages = [
            Message::ListSelected(1),
            Message::HomeOpened,
            Message::SettingsClosed,
            Message::PropertiesClosed,
            Message::PropertyFormCancelled,
            Message::SortFormCancelled,
            Message::ThemeSelected(ThemeId::Light),
            Message::RefreshRequested,
            Message::AutoRefreshDue,
            Message::ListsRefreshed(Ok(LoadOutcome::Missing), None),
            Message::ListMenuOpened(1),
            Message::ExportListRequested(1),
            Message::ExportAllRequested,
            Message::ExportPathChosen(None),
            Message::ListsExported(Ok(())),
            Message::ImportCancelled,
            Message::SaveRequested,
            Message::AutosaveDue(1),
            Message::ErrorRetryRequested,
            Message::QuitRequested,
        ];

        for message in messages {
            assert!(WorkingMode::ReadOnly.allows(&message), "{message:?}");
        }
    }
}
