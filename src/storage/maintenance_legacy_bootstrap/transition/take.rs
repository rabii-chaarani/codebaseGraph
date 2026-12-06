use crate::storage::locks::{FixedControlError, FixedControlProblem as Problem};
use crate::storage::maintenance_budget::MemoryBox;
use crate::storage::maintenance_legacy_guard::{invalid, PreparedSourcePublication};

pub(super) fn prepared(
    publication: &mut Option<MemoryBox<PreparedSourcePublication>>,
) -> Result<MemoryBox<PreparedSourcePublication>, FixedControlError> {
    publication
        .take()
        .ok_or_else(|| invalid(Problem::InvalidRecord))
}
