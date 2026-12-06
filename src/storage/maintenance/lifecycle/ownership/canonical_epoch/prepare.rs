use crate::storage::locks::{
    encode_coordination_incarnation, FixedControlError, FixedControlScratch,
};
use crate::storage::maintenance::collection::budget::ReservedBytes;

use super::super::{ReferenceEpoch, REFERENCE_EPOCH_SIZE};
use super::{CanonicalEpochFrame, CanonicalEpochPaths};

mod cohort;
mod images;

/// Prepare exact E and E+1 bytes in the caller's reservation. This path only
/// observes the existing cohort and takes no locks.
pub(in crate::storage::maintenance::lifecycle::ownership) fn prepare_canonical_epoch_frame<'a>(
    paths: CanonicalEpochPaths<'a>,
    expected: &'a ReferenceEpoch,
    prepared: &'a mut ReservedBytes,
    read: &mut ReservedBytes,
    scratch: &mut FixedControlScratch,
) -> Result<CanonicalEpochFrame<'a>, FixedControlError> {
    let (cohort, next) = cohort::prepare(paths.cohort, expected, prepared, read, scratch)?;
    let bytes = &mut prepared.as_mut_slice()[..2 * REFERENCE_EPOCH_SIZE];
    images::write(&expected.record, next, bytes)?;
    Ok(CanonicalEpochFrame {
        paths,
        expected,
        bytes,
        cohort: cohort.stamp,
        coordination_header: encode_coordination_incarnation(expected.record.use_incarnation),
    })
}
