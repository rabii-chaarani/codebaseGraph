use super::{Table, ValidationIssue};

impl Table {
    pub(super) fn probe(&self) -> Result<(), ValidationIssue> {
        self.probes.set(
            self.probes
                .get()
                .checked_add(1)
                .ok_or(ValidationIssue::Overflow)?,
        );
        Ok(())
    }
}
