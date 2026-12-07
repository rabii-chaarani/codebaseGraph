use crate::storage::maintenance::lifecycle::admission::{
    check_entry, invalid, AdmissionError, FixedControlScratch, Kind, MutationGrant, Problem,
};

use super::Observation;

pub(super) fn require(
    held: &Observation<'_>,
    scratch: &mut FixedControlScratch,
    grant: &mut MutationGrant,
) -> Result<(), AdmissionError> {
    held.repository.check(scratch, grant)?;
    held.state.check(scratch, grant)?;
    if held.repository.stamp.map(|s| s.identity()) != Some(held.binding.repository)
        || held.state.stamp.map(|s| s.identity()) != Some(held.binding.state)
    {
        return Err(invalid(Problem::Changed));
    }
    check_entry(
        &held.binding.config_path,
        Kind::File,
        held.binding.config_stamp,
        scratch,
        grant,
    )
}
