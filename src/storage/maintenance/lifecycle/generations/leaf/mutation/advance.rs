use crate::storage::maintenance::collection::budget::MutationGrant;
use crate::storage::maintenance::lifecycle::generations::leaf::model::PreparedGeneration;
use {
    crate::storage::maintenance::lifecycle::admission::with_scoped_reference_invalidation,
    crate::storage::maintenance::lifecycle::admission::AdmissionError,
    crate::storage::maintenance::lifecycle::admission::EpochAdvance,
};

use super::GenerationMutation;

mod exclusion;
mod recheck;

impl PreparedGeneration {
    pub(crate) fn with_admitted(
        &mut self,
        grant: &mut MutationGrant,
        effect_entries: usize,
        apply: &mut impl FnMut(
            &GenerationMutation<'_>,
            &mut MutationGrant,
        ) -> Result<(), AdmissionError>,
    ) -> Result<EpochAdvance, AdmissionError> {
        grant.take_entries(self.effect_entries())?;
        let site =
            exclusion::LockedGeneration::acquire(&self.storage, &self.selection.inventory, grant)?;
        let leaf = *self.leaf();
        let checks = recheck::BoundChecks::new(&self.selection, &site, leaf);
        let binding = &mut self.binding;
        let mutation = GenerationMutation {
            managed: &site.root,
            parent: &site.directory,
            leaf: &leaf,
        };
        with_scoped_reference_invalidation(
            &mut self.scoped,
            None,
            grant,
            effect_entries,
            &mut |_, grant| checks.verify(binding, grant),
            &mut |_, grant| apply(&mutation, grant),
        )
    }
}
