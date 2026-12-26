use super::{GenerationCohortDone, PreparedGenerationCompletion};
use crate::storage::{
    locks::FixedControlError,
    maintenance::{
        collection::budget::MutationGrant, lifecycle::admission::PrivateMetadataMutation,
    },
};

impl PreparedGenerationCompletion {
    pub(crate) fn effects(&self) -> usize {
        self.update.effects()
    }
    pub(crate) fn publish(
        &self,
        mutation: &mut PrivateMetadataMutation<'_>,
        grant: &mut MutationGrant,
    ) -> Result<GenerationCohortDone, FixedControlError> {
        mutation.publish_control(&self.update, grant)?;
        Ok(GenerationCohortDone {
            managed: self.managed,
            removed: self.removed,
            cohort_digest: self.cohort_digest,
        })
    }
}
