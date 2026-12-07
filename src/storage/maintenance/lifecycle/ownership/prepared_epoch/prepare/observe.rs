use crate::storage::locks::{
    FixedControlError as Error, FixedControlProblem as Problem, FixedControlScratch,
};
use {
    crate::storage::maintenance::collection::budget::CleanupMemory,
    crate::storage::maintenance::collection::budget::ReservedBytes,
};

use super::super::super::read_reference_epoch;
use super::{PreparedEpoch, ReferenceDomain};

impl PreparedEpoch {
    /// Observe the current fixed image without taking an exclusive activity
    /// lock. An incomplete producer write leaves preparation unverified.
    pub(in crate::storage) fn prepare_local(
        domain: &ReferenceDomain,
        memory: &CleanupMemory,
        read: &mut ReservedBytes,
        scratch: &mut FixedControlScratch,
    ) -> Result<Self, Error> {
        let expected = read_reference_epoch(domain.artifact_root())
            .map_err(|_| Error::Invalid(Problem::InvalidRecord))?;
        Self::prepare(domain, &expected, memory, read, scratch)
    }
}
