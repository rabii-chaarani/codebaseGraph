mod active;

use super::{Accepted, Custody, Permission, PreparedLegacyStagingScope};
use crate::storage::locks::{FixedControlError, FixedControlProblem as Problem};
use crate::storage::maintenance::collection::budget::MutationGrant;
use {
    crate::storage::maintenance::legacy::guard::invalid,
    crate::storage::maintenance::legacy::guard::LegacyPhase,
};

pub(super) fn prepare(
    prepared: &mut PreparedLegacyStagingScope,
    permission: &Permission,
    custody: &Custody,
    mut accepted: Accepted,
    grant: &mut MutationGrant,
) -> Result<Accepted, FixedControlError> {
    match accepted.record.phase {
        LegacyPhase::Preparing => return Ok(accepted),
        LegacyPhase::Active => {}
        _ => return Err(invalid(Problem::Busy)),
    }
    active::make_preparing(prepared, permission, &mut accepted.record)?;
    let Some(publication) = prepared.publication.as_ref() else {
        prepared.enrollment_waiting = true;
        return Err(invalid(Problem::Busy));
    };
    accepted.commit = publication.publish(
        &custody.state,
        accepted.binding,
        accepted.commit,
        accepted.record,
        grant,
    )?;
    Ok(accepted)
}
