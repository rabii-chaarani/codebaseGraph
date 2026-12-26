use crate::storage::maintenance::lifecycle::admission::{
    AdmissionError, FixedControlScratch, MutationGrant,
};

use super::Observation;

mod entries;

pub(super) fn require_empty(
    held: &mut Observation<'_>,
    scratch: &mut FixedControlScratch,
    grant: &mut MutationGrant,
) -> Result<(), AdmissionError> {
    held.workers.check(scratch, grant)?;
    held.phases.check(scratch, grant)?;
    let allowed = (held.direct && held.phases.stamp.is_some()).then_some(b"phases".as_slice());
    entries::require_only(
        held.workers,
        allowed,
        scratch,
        held.directory_scratch,
        grant,
    )?;
    entries::require_only(held.phases, None, scratch, held.directory_scratch, grant)
}
