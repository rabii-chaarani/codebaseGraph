mod administrative;
mod member;
mod payload;

use crate::storage::locks::FixedControlError;
use crate::storage::maintenance::collection::budget::CleanupMemory;
use crate::storage::maintenance::legacy::bootstrap::source_observation::accepted_source_observation;
use crate::storage::maintenance::legacy::bootstrap::PreparedLegacyScope;
use crate::storage::maintenance::legacy::guard::LegacyScopeKind;

impl PreparedLegacyScope {
    pub(crate) fn has_accepted_job(
        &mut self,
        memory: &CleanupMemory,
    ) -> Result<bool, FixedControlError> {
        if !self.binding.is_current()? {
            return Ok(false);
        }
        let accepted =
            accepted_source_observation(&self.location.root, &self.paths.controls, memory)?;
        let Some(accepted) = accepted else {
            return Ok(false);
        };
        let (binding, record) = &*accepted;
        if self.location.kind == LegacyScopeKind::ManagedAdministration {
            return Ok(administrative::matches(self, binding, record));
        }
        Ok(member::matches(self, binding, record) && payload::matches(self, record))
    }
}
