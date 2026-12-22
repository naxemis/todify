// Copyright (c) 2026 naxemis
// AGPL 3.0

use std::collections::VecDeque;
use std::path::PathBuf;

/// A problem that does not stop the app; a toast tells about it.
pub(super) enum Warning {
    /// Holds the copy of the unusable `lists.json`, if there was one.
    ListsRecovered(Option<PathBuf>),
    StartupSnapshotFailed,
    /// A file was replaced, but the data folder could not be synced, so the
    /// change may not survive a crash.
    DirectorySyncFailed,
}

impl Warning {
    /// The title and the message of the toast for the warning.
    // Full Release (app/errors): these texts move to the message catalog.
    #[cfg_attr(
        not(test),
        expect(dead_code, reason = "The toast view will show these texts")
    )]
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
            Warning::StartupSnapshotFailed => (
                "Could not save the startup snapshot of your lists",
                "Todify will keep working, but there is no copy of the lists from before this \
                 session."
                    .to_owned(),
            ),
            Warning::DirectorySyncFailed => (
                "Could not confirm a write to disk",
                "Todify will keep working, but a power failure could undo its latest changes to \
                 your files."
                    .to_owned(),
            ),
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
}

impl WarningQueue {
    /// Adds the warning at the end. A failed directory sync is skipped when
    /// one is already in the queue, also as the visible toast: every write can
    /// report it again.
    pub(super) fn push(&mut self, warning: Warning) {
        let is_repeated = matches!(warning, Warning::DirectorySyncFailed)
            && self
                .warnings
                .iter()
                .any(|queued| matches!(queued, Warning::DirectorySyncFailed));

        if !is_repeated {
            self.warnings.push_back(warning);
        }
    }

    /// The warning of the visible toast. `None` when there is no toast.
    #[cfg_attr(
        not(test),
        expect(dead_code, reason = "The toast view will show this warning")
    )]
    pub(super) fn current(&self) -> Option<&Warning> {
        self.warnings.front()
    }

    /// The number of the visible toast. `None` when there is no toast.
    pub(super) fn toast_number(&self) -> Option<u64> {
        (!self.warnings.is_empty()).then_some(self.toast_number)
    }

    /// Closes the visible toast, so the next warning shows. Does nothing
    /// without a toast.
    pub(super) fn dismiss(&mut self) {
        if self.warnings.pop_front().is_some() {
            self.toast_number += 1;
        }
    }

    /// Closes the visible toast when its time ran out. Does nothing when
    /// `number` belongs to a toast that is already closed: its timer message
    /// may have been on the way while it was closed.
    pub(super) fn expire(&mut self, number: u64) {
        if number == self.toast_number {
            self.dismiss();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A queue with a recovery first and a failed startup snapshot second.
    fn two_warnings() -> WarningQueue {
        let mut queue = WarningQueue::default();
        queue.push(Warning::ListsRecovered(None));
        queue.push(Warning::StartupSnapshotFailed);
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
            Some(Warning::StartupSnapshotFailed)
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
            Some(Warning::StartupSnapshotFailed)
        ));
    }

    #[test]
    fn the_current_number_closes_the_toast() {
        let mut queue = two_warnings();
        let number = queue.toast_number().unwrap();

        queue.expire(number);

        assert!(matches!(
            queue.current(),
            Some(Warning::StartupSnapshotFailed)
        ));
    }

    #[test]
    fn a_repeated_sync_warning_is_skipped() {
        let mut queue = WarningQueue::default();
        queue.push(Warning::DirectorySyncFailed);
        // The first one is the visible toast, the second one waits.
        queue.push(Warning::StartupSnapshotFailed);
        queue.push(Warning::DirectorySyncFailed);

        queue.dismiss();
        queue.dismiss();

        assert!(queue.current().is_none());
    }

    #[test]
    fn a_waiting_sync_warning_is_not_added_again() {
        let mut queue = two_warnings();
        queue.push(Warning::DirectorySyncFailed);
        queue.push(Warning::DirectorySyncFailed);

        assert_eq!(queue.warnings.len(), 3);
    }

    #[test]
    fn a_closed_sync_warning_can_be_added_again() {
        let mut queue = WarningQueue::default();
        queue.push(Warning::DirectorySyncFailed);
        queue.dismiss();

        queue.push(Warning::DirectorySyncFailed);

        assert!(matches!(
            queue.current(),
            Some(Warning::DirectorySyncFailed)
        ));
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
