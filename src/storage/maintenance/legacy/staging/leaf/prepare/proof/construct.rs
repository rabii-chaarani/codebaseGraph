use super::super::PreparedStagingLeaf;
use super::SourceProof;
use crate::storage::maintenance::collection::budget::MemoryReservation;
use crate::storage::maintenance::collection::candidate::LegacyStagingCohortLeaf;
use crate::storage::maintenance::legacy::bootstrap::LegacySourceOwner;
use std::fs::File;

impl SourceProof {
    pub(in crate::storage::maintenance::legacy::staging::leaf::prepare) fn new(
        cohort: &LegacyStagingCohortLeaf,
        owner: &LegacySourceOwner,
    ) -> Self {
        Self {
            association: *cohort.association(),
            certificate: *cohort.certificate(),
            original: *cohort.original_source(),
            current: owner.closed_version(),
        }
    }

    pub(in crate::storage::maintenance::legacy::staging::leaf::prepare) fn into_prepared(
        self,
        file: File,
        floor: MemoryReservation,
    ) -> PreparedStagingLeaf {
        PreparedStagingLeaf {
            _payload: file,
            association: self.association,
            certificate: self.certificate,
            original: self.original,
            current: self.current,
            _floor: floor,
        }
    }
}
