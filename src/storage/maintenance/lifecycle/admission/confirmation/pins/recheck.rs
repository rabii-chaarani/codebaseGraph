mod entry;

use super::super::super::{AdmissionError, FixedControlScratch, MutationGrant};
use super::{LegacyConfirmationSource, PreparedLegacyConfirmationSource};

impl PreparedLegacyConfirmationSource {
    pub(crate) fn facts(&self) -> LegacyConfirmationSource {
        self.facts
    }

    /// Complete fixed observations repeat under caller-owned source exclusions.
    pub(crate) fn recheck(
        &self,
        scratch: &mut FixedControlScratch,
        grant: &mut MutationGrant,
    ) -> Result<(), AdmissionError> {
        for (index, (entry, pin)) in self.entries.iter().zip(&self.pins).enumerate() {
            grant.take_entry()?;
            entry::recheck(index, entry, pin.as_ref(), scratch)?;
        }
        Ok(())
    }
}
