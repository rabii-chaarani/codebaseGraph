use crate::storage::locks::{FixedControlError, FixedControlProblem as Problem};
use crate::storage::maintenance::collection::budget::MemoryBox;
use {
    crate::storage::maintenance::legacy::guard::invalid,
    crate::storage::maintenance::legacy::guard::PreparedSourcePublication,
};

pub(super) fn prepared(
    publication: &mut Option<MemoryBox<PreparedSourcePublication>>,
) -> Result<MemoryBox<PreparedSourcePublication>, FixedControlError> {
    publication
        .take()
        .ok_or_else(|| invalid(Problem::InvalidRecord))
}
