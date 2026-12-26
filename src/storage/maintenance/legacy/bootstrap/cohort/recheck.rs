use super::super::PreparedLegacyScope;
use super::AcceptedLegacyRootCohort;
use crate::storage::locks::FixedControlError;
use crate::storage::maintenance::collection::budget::CleanupMemory;

impl AcceptedLegacyRootCohort {
    pub(in crate::storage::maintenance::legacy::bootstrap) fn matches(
        &self,
        prepared: &PreparedLegacyScope,
        memory: &CleanupMemory,
    ) -> Result<bool, FixedControlError> {
        if prepared.captured.controls.cohort_scope != self.scope
            || prepared.captured.entries[0].stamp.map(|s| s.identity())
                != Some(self.controls.binding.root)
        {
            return Ok(false);
        }
        self.current(memory)
    }

    pub(in crate::storage::maintenance::legacy::bootstrap) fn current(
        &self,
        memory: &CleanupMemory,
    ) -> Result<bool, FixedControlError> {
        let _floor = memory.reserve(24576).map_err(FixedControlError::Resource)?;
        if !self.target_binding.borrow_mut().is_current()? {
            return Ok(false);
        }
        let Some(current) = self.controls.reopen()? else {
            return Ok(false);
        };
        self.receipts.current(&current.root)
    }
}
