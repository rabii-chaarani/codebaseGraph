use crate::storage::maintenance::inspection::validation::{RawRowsMatch, ValidationIssue};

impl RawRowsMatch {
    pub(in crate::storage::maintenance::inspection::validation::join) fn pass(
        &mut self,
    ) -> Result<(), ValidationIssue> {
        add(&mut self.passes)
    }

    pub(in crate::storage::maintenance::inspection::validation::join) fn event(
        &mut self,
    ) -> Result<(), ValidationIssue> {
        add(&mut self.events)
    }

    pub(in crate::storage::maintenance::inspection::validation::join) fn collision_batch(
        &mut self,
    ) -> Result<(), ValidationIssue> {
        add(&mut self.collision_batches)
    }
}

fn add(value: &mut u64) -> Result<(), ValidationIssue> {
    *value = value.checked_add(1).ok_or(ValidationIssue::Overflow)?;
    Ok(())
}
