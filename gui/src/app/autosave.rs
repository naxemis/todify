// Copyright (c) 2026 naxemis
// AGPL 3.0

/// The countdown to an autosave. Every change of the lists starts it again.
#[derive(Default)]
pub(super) struct AutosaveTimer {
    /// The number of the last change. It grows with every start, so a message of
    /// an earlier countdown cannot save before the time of a later one.
    change_number: u64,
    /// Whether a countdown is running.
    running: bool,
}

impl AutosaveTimer {
    /// Starts the countdown again, under a new number.
    pub(super) fn restart(&mut self) {
        self.change_number += 1;
        self.running = true;
    }

    /// Stops the countdown. The number stays, so the next start does not repeat
    /// it.
    pub(super) fn stop(&mut self) {
        self.running = false;
    }

    /// The number of the running countdown. `None` when none is running.
    pub(super) fn number(&self) -> Option<u64> {
        self.running.then_some(self.change_number)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_new_timer_has_no_number() {
        let timer = AutosaveTimer::default();

        assert!(timer.number().is_none());
    }

    #[test]
    fn every_start_gives_a_new_number() {
        let mut timer = AutosaveTimer::default();
        timer.restart();
        let first = timer.number();

        timer.restart();

        assert!(first.is_some());
        assert!(timer.number().is_some());
        assert_ne!(timer.number(), first);
    }

    #[test]
    fn stopping_removes_the_number() {
        let mut timer = AutosaveTimer::default();
        timer.restart();

        timer.stop();

        assert!(timer.number().is_none());
    }

    #[test]
    fn a_start_after_a_stop_does_not_repeat_the_number() {
        let mut timer = AutosaveTimer::default();
        timer.restart();
        let stopped = timer.number();
        timer.stop();

        timer.restart();

        assert!(timer.number().is_some());
        assert_ne!(timer.number(), stopped);
    }
}
