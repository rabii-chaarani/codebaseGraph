use super::ExitOutcome;
use std::fmt;

impl fmt::Display for ExitOutcome {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if let Some(reason) = self.failure_reason() {
            return f.write_str(reason);
        }
        write!(
            f,
            "build exited (code {:?}, signal {:?})",
            self.code, self.signal
        )
    }
}

impl ExitOutcome {
    fn failure_reason(&self) -> Option<&str> {
        self.supervision_error
            .as_deref()
            .or((!self.containment_empty)
                .then_some("containment_unknown: cleanup could not be proven"))
            .or(self.cancelled.then_some("build cancelled"))
    }
}
