use crate::error::NativeError;

use super::super::super::{invalid, ArtifactCohortRecord, CohortOrigin};
use super::ArtifactUseLease;

impl ArtifactUseLease {
    pub(in crate::storage::maintenance::lifecycle::ownership::artifact_use) fn record(
        &self,
        origin: CohortOrigin,
    ) -> Result<ArtifactCohortRecord, NativeError> {
        self.revalidate()?;
        Ok(ArtifactCohortRecord {
            version: 2,
            root: self.identity,
            coordination: self.lock.identity()?,
            coordination_incarnation: self
                .lock
                .coordination_incarnation()?
                .ok_or_else(|| invalid("artifact_coordination_incarnation_unknown"))?,
            origin,
        })
    }
}
