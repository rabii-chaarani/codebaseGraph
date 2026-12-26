use crate::storage::maintenance::legacy::engine::{Action, LegacyWork};

impl LegacyWork {
    pub(crate) fn requires_legacy_confirmation(&self) -> bool {
        match &self.action {
            Action::Native(work) => work.requires_legacy_confirmation(),
            Action::Pending | Action::Staging(_) => false,
            Action::Enrollment(prepared) => prepared.needs_confirmation,
            Action::Administration(prepared) => prepared.enrollment.needs_confirmation,
        }
    }
}
