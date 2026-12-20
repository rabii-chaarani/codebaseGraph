mod lease;
mod proof;
pub(in crate::storage::maintenance::legacy::bootstrap::staging_enrollment) mod roots;
mod state;

use super::{admission::Permission, PreparedLegacyStagingScope};
use crate::storage::locks::FixedControlError;
pub(in crate::storage::maintenance::legacy::bootstrap::staging_enrollment) use proof::Custody;
use {
    crate::storage::maintenance::collection::budget::CleanupMemory,
    crate::storage::maintenance::collection::budget::MutationGrant,
};

pub(super) fn acquire(
    prepared: &mut PreparedLegacyStagingScope,
    permission: &Permission,
    grant: &mut MutationGrant,
    memory: &CleanupMemory,
) -> Result<Custody, FixedControlError> {
    let floor = crate::storage::maintenance::legacy::budget::owner(&prepared.root, memory)?;
    let roots = roots::open(prepared)?;
    let entries = proof::entries::capture(prepared, permission)?;
    let gate = lease::gate(prepared, entries.gate, &roots.root, grant)?;
    let owner = lease::owner(prepared, entries.owner, &roots.root, grant)?;
    let (state, created) = state::open(prepared, entries.state, &roots.root, grant)?;
    Ok(Custody {
        state,
        owner,
        gate,
        roots,
        created,
        floor,
    })
}
