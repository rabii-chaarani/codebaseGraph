mod entrypoints;

use super::record;
use crate::storage::locks::{FixedControlError, FixedControlProblem as Problem};
use crate::storage::maintenance::legacy::bootstrap::LegacySourceOwner;
use {
    crate::storage::maintenance::collection::budget::CleanupMemory,
    crate::storage::maintenance::collection::budget::MemoryBox,
};
use {
    crate::storage::maintenance::legacy::guard::invalid,
    crate::storage::maintenance::legacy::guard::LegacyPhase,
    crate::storage::maintenance::legacy::guard::PreparedSourcePublication,
};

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
