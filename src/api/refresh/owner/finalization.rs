use super::{RefreshExitFinalizer, RefreshTerminal};
use std::thread;

impl Drop for RefreshExitFinalizer<'_> {
    fn drop(&mut self) {
        let terminal = self.terminal.take();
        if thread::panicking() {
            drop(terminal);
            self.state.set_error(
                "failed",
                "refresh supervisor panicked during teardown".into(),
            );
            return;
        }
        match terminal {
            Some(RefreshTerminal::Stopped) => self.state.mark_stopped(),
            Some(RefreshTerminal::Disabled(reason)) => self.state.disable("disabled", reason),
            Some(RefreshTerminal::Failed(error)) => self.state.set_error("failed", error),
            None => self.state.set_error(
                "failed",
                "refresh supervisor exited without a disposition".into(),
            ),
        }
    }
}
