use crate::storage::locks::{FixedControlError as Error, FixedControlScratch};
use crate::storage::maintenance::collection::budget::CleanupMemory;

use super::super::REFERENCE_EPOCH_SIZE;
use super::{PreparedEpoch, ReferenceDomain, ReferenceEpoch};

mod verify;

pub(crate) fn expected_reference_current(
    domain: &ReferenceDomain,
    expected: &ReferenceEpoch,
    memory: &CleanupMemory,
) -> Result<bool, Error> {
    let mut scratch = FixedControlScratch::new(
        memory
            .reserve(FixedControlScratch::required_bytes())
            .map_err(Error::Resource)?,
    )?;
    let mut read = memory
        .reserve(REFERENCE_EPOCH_SIZE)
        .map_err(Error::Resource)?
        .bytes(REFERENCE_EPOCH_SIZE)
        .map_err(Error::Resource)?;
    let prepared = PreparedEpoch::prepare(domain, expected, memory, &mut read, &mut scratch)?;
    verify::current(&prepared.frame(), &mut read, &mut scratch)
}
