use crate::error::NativeError;
use crate::storage::locks::RootedDirectory;

use super::super::super::{invalid, CohortOrigin};
use super::{controls, pin, ArtifactUseLease};

mod record;

impl ArtifactUseLease {
    pub(in crate::storage::maintenance::lifecycle::ownership::artifact_use) fn write_guarded_creation_record(
        &self,
    ) -> Result<(), NativeError> {
        let mut incarnation = [0; 32];
        getrandom::fill(&mut incarnation)
            .map_err(|_| invalid("artifact_coordination_entropy_unavailable"))?;
        self.revalidate()?;
        // Failure to anchor optional provenance leaves the primary use
        // operation available and does not publish a header or cohort.
        let Ok(anchor) = RootedDirectory::open(&self.root, self.identity) else {
            return Ok(());
        };
        pin::initialize(&anchor, &self.lock, incarnation)?;
        controls::publish(&anchor, &self.lock, incarnation);
        let cohort = self.record(CohortOrigin::GuardedCreation)?;
        let _written = record::publish(&anchor, &cohort)?;
        self.revalidate()
    }
}
