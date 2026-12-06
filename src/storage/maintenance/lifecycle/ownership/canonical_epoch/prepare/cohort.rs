use std::path::Path;

use crate::storage::locks::{FixedControlError as Error, FixedControlScratch};
use crate::storage::maintenance::collection::budget::ReservedBytes;

use super::super::super::ReferenceEpoch;

mod checks;
mod observation;

use observation::Cohort;

pub(super) fn prepare(
    path: &Path,
    expected: &ReferenceEpoch,
    prepared: &mut ReservedBytes,
    read: &mut ReservedBytes,
    scratch: &mut FixedControlScratch,
) -> Result<(Cohort, u64), Error> {
    let next = checks::next(expected, prepared, read)?;
    let cohort = observation::observe(path, &expected.record, prepared, read, scratch)?;
    Ok((cohort, next))
}
