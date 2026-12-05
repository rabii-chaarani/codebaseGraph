use super::PreparedLegacyScope;
use crate::storage::locks::{FixedControlError, FixedControlProblem as Problem};
use crate::storage::maintenance_budget::MutationGrant;
use crate::storage::maintenance_legacy_bootstrap::enrollment::settlement::facts::Accepted;
use crate::storage::maintenance_legacy_guard::invalid;
use std::fs::File;

pub(super) fn publish(
    prepared: &mut PreparedLegacyScope,
    state: &File,
    accepted: &mut Accepted,
    grant: &mut MutationGrant,
) -> Result<(), FixedControlError> {
    let Some(publication) = prepared.publication.as_ref() else {
        prepared.enrollment_waiting = true;
        return Err(invalid(Problem::Busy));
    };
    accepted.commit = publication.publish(
        state,
        accepted.binding,
        accepted.commit,
        accepted.record,
        grant,
    )?;
    Ok(())
}
