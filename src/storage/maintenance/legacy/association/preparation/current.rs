use crate::storage::maintenance::legacy::association::{
    fixed, CleanupMemory, LegacyAssociationPreparation, LegacyIssue, ReferenceDomain,
};

use crate::storage::maintenance::lifecycle::ownership::expected_reference_current;

use super::start::directories::paths;

mod directories;

impl LegacyAssociationPreparation {
    pub(super) fn current(
        &self,
        domain: &ReferenceDomain,
        memory: &CleanupMemory,
        cancel: &dyn Fn() -> bool,
    ) -> Result<(), LegacyIssue> {
        if cancel() {
            return Err(LegacyIssue::Cancelled);
        }
        self.database_stamp.recheck(&self.database).map_err(fixed)?;
        self.manifest_stamp.recheck(&self.manifest).map_err(fixed)?;
        let mut scratch = paths::scratch(memory)?;
        directories::require_current(self, &mut scratch)?;
        if !self.closed_source_authorized
            && !expected_reference_current(domain, &self.expected, memory).map_err(fixed)?
        {
            return Err(LegacyIssue::Changed);
        }
        Ok(())
    }
}
