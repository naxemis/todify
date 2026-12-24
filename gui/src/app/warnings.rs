// Copyright (c) 2026 naxemis
// AGPL 3.0

use std::collections::VecDeque;
use std::mem::discriminant;
use std::path::PathBuf;
use std::sync::Arc;
use todify_core::errors::storage_error::StorageError;

use super::errors::error_detail;

/// A problem that does not stop the app; a toast tells about it.
pub(super) enum Warning {
    /// Holds the copy of the unusable `lists.json`, if there was one.
    ListsRecovered(Option<PathBuf>),
    /// Holds why the startup snapshot could not be saved.
    StartupSnapshotFailed(Arc<StorageError>),
    /// A file was replaced, but the data folder could not be synced, so the
    /// change may not survive a crash. Holds why the sync failed.
    DirectorySyncFailed(Arc<StorageError>),
    /// The lists could not be read again, so the ones on screen stay. Holds why
    /// the read failed; `None` when it did not fail, but `lists.json` is gone or
    /// only a backup loads.
    ListsRefreshFailed(Option<Arc<StorageError>>),
    /// The lists could not be saved by an autosave, so the changes are only in
    /// memory. Holds why the save failed. It is a toast and not a dialog,
    /// because an autosave starts on its own, also while the user is typing.
    AutosaveFailed(Arc<StorageError>),
    /// The preferences could not be saved, so the chosen theme lasts only until
    /// the window closes. Holds why the save failed.
    PreferencesSaveFailed(Arc<StorageError>),
    /// The preferences could not be read at startup, so the default ones are in
    /// use. Holds why the read failed.
    PreferencesLoadFailed(Arc<StorageError>),
}

impl Warning {
    /// The title and the message of the toast for the warning.
    // Full Release (app/errors): these texts move to the message catalog.
    pub(super) fn text(&self) -> (&'static str, String) {
        match self {
            Warning::ListsRecovered(None) => (
                "Lists recovered",
                "Lists were recovered from a backup.".to_owned(),
            ),
            Warning::ListsRecovered(Some(path)) => (
                "Lists recovered",
                format!(
                    "Lists were recovered from a backup. The damaged file was kept as {}",
                    path.display()
                ),
            ),
            Warning::StartupSnapshotFailed(_) => (
                "Could not save the startup snapshot of your lists",
                "Todify will keep working, but there is no copy of the lists from before this \
                 session."
                    .to_owned(),
            ),
            Warning::DirectorySyncFailed(_) => (
                "Could not confirm a write to disk",
                "Todify will keep working, but a power failure could undo its latest changes to \
                 your files."
                    .to_owned(),
            ),
            Warning::ListsRefreshFailed(_) => (
                "Could not refresh lists",
                "The lists on screen may be out of date. Todify will keep trying.".to_owned(),
            ),
            Warning::AutosaveFailed(_) => (
                "Could not save lists",
                "Your changes are still here. Todify will try again after your next change."
                    .to_owned(),
            ),
            Warning::PreferencesSaveFailed(_) => (
                "Could not save settings",
                "The new theme stays until you close Todify. Choose it again to retry.".to_owned(),
            ),
            Warning::PreferencesLoadFailed(_) => (
                "Could not load settings",
                "Todify is using the default settings. The settings file is damaged or cannot be \
                 read."
                    .to_owned(),
            ),
        }
    }

    /// The technical detail of the warning, which the toast hides behind "More
    /// details". `None` when there is nothing to add to the message.
    pub(super) fn detail(&self) -> Option<String> {
        match self {
            // The message already names the kept file.
            Warning::ListsRecovered(_) => None,
            Warning::StartupSnapshotFailed(error)
            | Warning::DirectorySyncFailed(error)
            | Warning::AutosaveFailed(error)
            | Warning::PreferencesSaveFailed(error)
            | Warning::PreferencesLoadFailed(error) => Some(error_detail(error)),
            Warning::ListsRefreshFailed(cause) => cause.as_deref().map(error_detail),
        }
    }
}

/// The warnings waiting to be seen, shown one at a time: the first one is the
/// visible toast.
#[derive(Default)]
pub(super) struct WarningQueue {
    warnings: VecDeque<Warning>,
    /// The number of the current toast. It grows with every closed toast, so a
    /// timer of an earlier one cannot close a later one.
    toast_number: u64,
    /// Whether the visible toast shows its technical detail.
    details_expanded: bool,
}

impl WarningQueue {
    /// Adds the warning at the end. A failed directory sync, refresh, autosave
    /// or save of the preferences is skipped when one of its kind is already in
    /// the queue, also as the visible toast: every write, refresh or save can
    /// report it again. The cause of the first one stays.
    pub(super) fn push(&mut self, warning: Warning) {
        let can_recur = matches!(
            warning,
            Warning::DirectorySyncFailed(_)
                | Warning::ListsRefreshFailed(_)
                | Warning::AutosaveFailed(_)
                | Warning::PreferencesSaveFailed(_)
        );
        // The discriminant tells the variant apart and ignores what it holds.
        let is_repeated = can_recur
            && self
                .warnings
                .iter()
                .any(|queued| discriminant(queued) == discriminant(&warning));

        if !is_repeated {
            self.warnings.push_back(warning);
        }
    }

    /// The warning of the visible toast. `None` when there is no toast.
    pub(super) fn current(&self) -> Option<&Warning> {
        self.warnings.front()
    }

    /// The number of the visible toast. `None` when there is no toast.
    fn toast_number(&self) -> Option<u64> {
        (!self.warnings.is_empty()).then_some(self.toast_number)
    }

    /// The number of the toast whose time is running. `None` when there is no
    /// toast, or when its detail is expanded, so it stays while it is read.
    pub(super) fn timer_number(&self) -> Option<u64> {
        self.toast_number().filter(|_| !self.details_expanded)
    }

    /// Whether the visible toast shows its technical detail.
    pub(super) fn details_expanded(&self) -> bool {
        self.details_expanded
    }

    /// Shows or hides the technical detail of the visible toast. Does nothing
    /// without a toast or when its warning has no detail.
    pub(super) fn toggle_details(&mut self) {
        if self.current().and_then(Warning::detail).is_some() {
            self.details_expanded = !self.details_expanded;
        }
    }

    /// Closes the visible toast, so the next warning shows with its detail
    /// hidden. Does nothing without a toast.
    pub(super) fn dismiss(&mut self) {
        if self.warnings.pop_front().is_some() {
            self.toast_number += 1;
            self.details_expanded = false;
        }
    }

    /// Removes the failed autosave, which a successful save of the lists makes
    /// untrue, as [`Self::remove_obsolete`] does.
    pub(super) fn remove_autosave_failure(&mut self) {
        self.remove_obsolete(|queued| matches!(queued, Warning::AutosaveFailed(_)));
    }

    /// Removes the failed save of the preferences, which a successful one makes
    /// untrue, as [`Self::remove_obsolete`] does.
    pub(super) fn remove_preferences_save_failure(&mut self) {
        self.remove_obsolete(|queued| matches!(queued, Warning::PreferencesSaveFailed(_)));
    }

    /// Removes the warning that `is_obsolete` picks. As the visible toast it
    /// closes like a dismissed one; a waiting one goes without touching the
    /// visible toast. Does nothing without it.
    fn remove_obsolete(&mut self, is_obsolete: impl Fn(&Warning) -> bool) {
        // There is at most one, because `push` skips a repeated one of the kinds
        // that are removed this way.
        let position = self.warnings.iter().position(is_obsolete);

        match position {
            // Not `remove`: closing the visible toast also needs a new number
            // and a hidden detail for the next one.
            Some(0) => self.dismiss(),
            Some(index) => {
                self.warnings.remove(index);
            }
            None => {}
        }
    }

    /// Closes the visible toast when its time ran out. Does nothing when
    /// `number` belongs to a toast that is already closed, or when the detail
    /// is expanded: the timer message may have been on the way while the toast
    /// was closed or expanded.
    pub(super) fn expire(&mut self, number: u64) {
        if self.timer_number() == Some(number) {
            self.dismiss();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io;

    /// An error to serve as a cause; `path` tells two causes apart.
    fn cause(path: &str) -> Arc<StorageError> {
        Arc::new(StorageError::Io {
            path: PathBuf::from(path),
            source: io::Error::other("Access denied"),
        })
    }

    /// A failed startup snapshot, a warning that has a detail.
    fn failed_snapshot() -> Warning {
        Warning::StartupSnapshotFailed(cause("lists.json"))
    }

    /// A failed directory sync with the cause at `path`.
    fn failed_sync(path: &str) -> Warning {
        Warning::DirectorySyncFailed(cause(path))
    }

    /// A failed refresh with the cause at `path`.
    fn failed_refresh(path: &str) -> Warning {
        Warning::ListsRefreshFailed(Some(cause(path)))
    }

    /// A failed autosave with the cause at `path`.
    fn failed_autosave(path: &str) -> Warning {
        Warning::AutosaveFailed(cause(path))
    }

    /// A failed save of the preferences with the cause at `path`.
    fn failed_preferences_save(path: &str) -> Warning {
        Warning::PreferencesSaveFailed(cause(path))
    }

    /// A queue with a recovery first and a failed startup snapshot second.
    fn two_warnings() -> WarningQueue {
        let mut queue = WarningQueue::default();
        queue.push(Warning::ListsRecovered(None));
        queue.push(failed_snapshot());
        queue
    }

    #[test]
    fn warnings_show_in_the_order_they_were_added() {
        let queue = two_warnings();

        assert!(matches!(
            queue.current(),
            Some(Warning::ListsRecovered(None))
        ));
    }

    #[test]
    fn dismissing_shows_the_next_warning() {
        let mut queue = two_warnings();

        queue.dismiss();

        assert!(matches!(
            queue.current(),
            Some(Warning::StartupSnapshotFailed(_))
        ));
    }

    #[test]
    fn an_old_number_closes_nothing() {
        let mut queue = two_warnings();
        let old_number = queue.toast_number().unwrap();
        queue.dismiss();

        queue.expire(old_number);

        assert!(matches!(
            queue.current(),
            Some(Warning::StartupSnapshotFailed(_))
        ));
    }

    #[test]
    fn the_current_number_closes_the_toast() {
        let mut queue = two_warnings();
        let number = queue.toast_number().unwrap();

        queue.expire(number);

        assert!(matches!(
            queue.current(),
            Some(Warning::StartupSnapshotFailed(_))
        ));
    }

    #[test]
    fn a_repeated_sync_warning_is_skipped() {
        let mut queue = WarningQueue::default();
        queue.push(failed_sync("data"));
        // The first one is the visible toast, the second one waits.
        queue.push(failed_snapshot());
        queue.push(failed_sync("data"));

        queue.dismiss();
        queue.dismiss();

        assert!(queue.current().is_none());
    }

    #[test]
    fn a_waiting_sync_warning_is_not_added_again() {
        let mut queue = two_warnings();
        queue.push(failed_sync("data"));
        queue.push(failed_sync("data"));

        assert_eq!(queue.warnings.len(), 3);
    }

    #[test]
    fn a_closed_sync_warning_can_be_added_again() {
        let mut queue = WarningQueue::default();
        queue.push(failed_sync("data"));
        queue.dismiss();

        queue.push(failed_sync("data"));

        assert!(matches!(
            queue.current(),
            Some(Warning::DirectorySyncFailed(_))
        ));
    }

    #[test]
    fn a_repeated_sync_warning_keeps_the_first_cause() {
        let mut queue = WarningQueue::default();
        queue.push(failed_sync("first"));

        queue.push(failed_sync("second"));

        let detail = queue.current().and_then(Warning::detail);
        assert_eq!(detail.as_deref(), Some("first: Access denied"));
    }

    #[test]
    fn a_waiting_refresh_warning_is_not_added_again() {
        let mut queue = two_warnings();
        queue.push(failed_refresh("first"));

        queue.push(failed_refresh("second"));
        queue.push(Warning::ListsRefreshFailed(None));

        assert_eq!(queue.warnings.len(), 3);
    }

    #[test]
    fn a_closed_refresh_warning_can_be_added_again() {
        let mut queue = WarningQueue::default();
        queue.push(failed_refresh("lists.json"));
        queue.dismiss();

        queue.push(failed_refresh("lists.json"));

        assert!(matches!(
            queue.current(),
            Some(Warning::ListsRefreshFailed(_))
        ));
    }

    #[test]
    fn a_waiting_autosave_warning_is_not_added_again() {
        let mut queue = two_warnings();
        queue.push(failed_autosave("first"));

        queue.push(failed_autosave("second"));

        assert_eq!(queue.warnings.len(), 3);
    }

    #[test]
    fn a_closed_autosave_warning_can_be_added_again() {
        let mut queue = WarningQueue::default();
        queue.push(failed_autosave("lists.json"));
        queue.dismiss();

        queue.push(failed_autosave("lists.json"));

        assert!(matches!(queue.current(), Some(Warning::AutosaveFailed(_))));
    }

    #[test]
    fn removing_the_visible_autosave_failure_shows_the_next_warning_collapsed() {
        let mut queue = WarningQueue::default();
        queue.push(failed_autosave("lists.json"));
        queue.push(failed_snapshot());
        queue.toggle_details();
        let old_number = queue.toast_number().unwrap();

        queue.remove_autosave_failure();

        assert!(matches!(
            queue.current(),
            Some(Warning::StartupSnapshotFailed(_))
        ));
        assert!(!queue.details_expanded());
        assert_ne!(queue.toast_number(), Some(old_number));
    }

    #[test]
    fn removing_a_waiting_autosave_failure_leaves_the_visible_toast_alone() {
        let mut queue = WarningQueue::default();
        queue.push(failed_snapshot());
        queue.push(failed_autosave("lists.json"));
        queue.toggle_details();
        let number = queue.toast_number();

        queue.remove_autosave_failure();

        assert_eq!(queue.warnings.len(), 1);
        assert!(queue.details_expanded());
        assert_eq!(queue.toast_number(), number);
    }

    #[test]
    fn removing_without_an_autosave_failure_does_nothing() {
        let mut queue = two_warnings();
        let number = queue.toast_number();

        queue.remove_autosave_failure();

        assert_eq!(queue.warnings.len(), 2);
        assert_eq!(queue.toast_number(), number);
    }

    #[test]
    fn a_waiting_preferences_save_warning_is_not_added_again() {
        let mut queue = two_warnings();
        queue.push(failed_preferences_save("first"));

        queue.push(failed_preferences_save("second"));

        assert_eq!(queue.warnings.len(), 3);
    }

    #[test]
    fn removing_one_failed_save_leaves_the_other() {
        let mut queue = WarningQueue::default();
        queue.push(failed_autosave("lists.json"));
        queue.push(failed_preferences_save("preferences.json"));

        queue.remove_preferences_save_failure();

        assert!(matches!(queue.current(), Some(Warning::AutosaveFailed(_))));
        assert_eq!(queue.warnings.len(), 1);
    }

    #[test]
    fn warnings_of_different_kinds_do_not_count_as_repeated() {
        let mut queue = WarningQueue::default();

        queue.push(failed_sync("data"));
        queue.push(failed_refresh("lists.json"));

        assert_eq!(queue.warnings.len(), 2);
    }

    #[test]
    fn a_failed_refresh_tells_its_cause_only_when_there_is_one() {
        let without_cause = Warning::ListsRefreshFailed(None);

        assert!(without_cause.detail().is_none());
        assert_eq!(
            failed_refresh("lists.json").detail().as_deref(),
            Some("lists.json: Access denied")
        );
    }

    #[test]
    fn toggling_shows_and_hides_the_detail() {
        let mut queue = WarningQueue::default();
        queue.push(failed_snapshot());

        queue.toggle_details();
        assert!(queue.details_expanded());

        queue.toggle_details();
        assert!(!queue.details_expanded());
    }

    #[test]
    fn toggling_a_warning_without_detail_does_nothing() {
        // The visible toast is the recovery; the warning with a detail waits.
        let mut queue = two_warnings();

        queue.toggle_details();

        assert!(!queue.details_expanded());
    }

    #[test]
    fn toggling_without_a_toast_does_nothing() {
        let mut queue = WarningQueue::default();

        queue.toggle_details();

        assert!(!queue.details_expanded());
    }

    #[test]
    fn the_toast_after_an_expanded_one_starts_collapsed() {
        let mut queue = WarningQueue::default();
        queue.push(failed_snapshot());
        queue.push(failed_sync("data"));
        queue.toggle_details();

        queue.dismiss();

        assert!(!queue.details_expanded());
    }

    #[test]
    fn a_new_warning_keeps_the_visible_toast_expanded() {
        let mut queue = WarningQueue::default();
        queue.push(failed_snapshot());
        queue.toggle_details();

        queue.push(failed_sync("data"));

        assert!(queue.details_expanded());
    }

    #[test]
    fn an_expanded_toast_has_no_timer_number() {
        let mut queue = WarningQueue::default();
        queue.push(failed_snapshot());

        queue.toggle_details();

        assert!(queue.timer_number().is_none());
    }

    #[test]
    fn the_current_number_keeps_an_expanded_toast() {
        let mut queue = WarningQueue::default();
        queue.push(failed_snapshot());
        let number = queue.timer_number().unwrap();
        // The timer message was already on the way.
        queue.toggle_details();

        queue.expire(number);

        assert!(queue.current().is_some());
    }

    #[test]
    fn a_collapsed_toast_can_expire_again() {
        let mut queue = WarningQueue::default();
        queue.push(failed_snapshot());
        let number = queue.timer_number().unwrap();
        queue.toggle_details();

        queue.toggle_details();
        assert_eq!(queue.timer_number(), Some(number));

        queue.expire(number);
        assert!(queue.current().is_none());
    }

    #[test]
    fn the_toast_after_a_dismissed_expanded_one_has_a_timer_number() {
        let mut queue = WarningQueue::default();
        queue.push(failed_snapshot());
        queue.push(failed_sync("data"));
        queue.toggle_details();

        queue.dismiss();

        assert!(queue.timer_number().is_some());
    }

    #[test]
    fn dismissing_an_empty_queue_does_nothing() {
        let mut queue = WarningQueue::default();

        queue.dismiss();

        assert!(queue.current().is_none());
        assert_eq!(queue.toast_number, 0);
        assert!(queue.toast_number().is_none());
    }

    #[test]
    fn a_recovery_has_no_detail() {
        let path = PathBuf::from("lists.corrupt.json");

        for warning in [
            Warning::ListsRecovered(None),
            Warning::ListsRecovered(Some(path)),
        ] {
            assert!(warning.detail().is_none());
        }
    }

    #[test]
    fn a_failed_snapshot_sync_and_save_tell_their_cause() {
        for warning in [
            failed_snapshot(),
            failed_sync("lists.json"),
            failed_autosave("lists.json"),
            failed_preferences_save("lists.json"),
        ] {
            assert_eq!(
                warning.detail().as_deref(),
                Some("lists.json: Access denied")
            );
        }
    }

    #[test]
    fn recovery_text_without_a_copy_names_no_file() {
        let (title, message) = Warning::ListsRecovered(None).text();

        assert_eq!(title, "Lists recovered");
        assert_eq!(message, "Lists were recovered from a backup.");
    }

    #[test]
    fn recovery_text_with_a_copy_has_its_path() {
        let path = PathBuf::from("lists.corrupt.json");

        let (title, message) = Warning::ListsRecovered(Some(path)).text();

        assert_eq!(title, "Lists recovered");
        assert_eq!(
            message,
            "Lists were recovered from a backup. The damaged file was kept as lists.corrupt.json"
        );
    }
}
