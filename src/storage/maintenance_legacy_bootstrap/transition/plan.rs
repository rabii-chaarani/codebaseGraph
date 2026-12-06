mod entrypoints;

use super::record;
use crate::storage::locks::{FixedControlError, FixedControlProblem as Problem};
use crate::storage::maintenance_budget::{CleanupMemory, MemoryBox};
use crate::storage::maintenance_legacy_bootstrap::LegacySourceOwner;
use crate::storage::maintenance_legacy_guard::{invalid, LegacyPhase, PreparedSourcePublication};

pub(super) fn prepare(
    owner: &LegacySourceOwner,
    next: LegacyPhase,
    memory: &CleanupMemory,
) -> Result<MemoryBox<PreparedSourcePublication>, FixedControlError> {
    if !owner.is_current(memory)? {
        return Err(invalid(Problem::Changed));
    }
    let after = record::next(owner.record, next)?;
    PreparedSourcePublication::prepare(owner.binding, owner.commit, after, memory)
}
