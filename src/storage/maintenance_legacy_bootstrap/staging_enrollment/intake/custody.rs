mod lease;
mod proof;
pub(in crate::storage::maintenance_legacy_bootstrap::staging_enrollment) mod roots;
mod state;

use super::{admission::Permission, PreparedLegacyStagingScope};
use crate::storage::locks::FixedControlError;
use crate::storage::maintenance_budget::{CleanupMemory, MutationGrant};
pub(in crate::storage::maintenance_legacy_bootstrap::staging_enrollment) use proof::Custody;

pub(super) fn acquire(
    prepared: &mut PreparedLegacyStagingScope,
    permission: &Permission,
    grant: &mut MutationGrant,
    memory: &CleanupMemory,
) -> Result<Custody, FixedControlError> {
    let floor = proof::reserve(&prepared.root, memory)?;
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
