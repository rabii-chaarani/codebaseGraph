use super::{directories::open, state, use_guards::early, write, Custody};
use crate::storage::locks::FixedControlError;
use crate::storage::maintenance_budget::{CleanupMemory, MutationGrant};
use crate::storage::maintenance_legacy_bootstrap::PreparedLegacyScope;
use crate::storage::maintenance_ownership::PreparedAutomaticDirect;

pub(in crate::storage::maintenance_legacy_bootstrap::enrollment) fn acquire(
    prepared: &mut PreparedLegacyScope,
    may_create: bool,
    automatic: Option<&mut PreparedAutomaticDirect>,
    grant: &mut MutationGrant,
    memory: &CleanupMemory,
) -> Result<Custody, FixedControlError> {
    let (directories, floor) = open(prepared, grant, memory)?;
    let (write, state_entry) = write::acquire(prepared, &directories.root, may_create, grant)?;
    let early = early::acquire(prepared, &directories, &write.writer, automatic, grant)?;
    let state = state::open(prepared, &directories.root, state_entry, grant)?;
    Ok(Custody {
        state,
        early,
        write,
        directories,
        floor,
    })
}
