mod conversion;
mod display;

use crate::storage::maintenance_budget;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum FixedControlProblem {
    InvalidPath,
    PathTooLong,
    WrongKind,
    Aliased,
    Changed,
    Oversized,
    BufferTooSmall,
    InvalidRecord,
    EpochMismatch,
    EpochExhausted,
    GuardMismatch,
    Busy,
}
#[derive(Debug)]
pub(crate) enum FixedControlError {
    Io(std::io::Error),
    Invalid(FixedControlProblem),
    Resource(maintenance_budget::ResourceLimit),
    Grant(maintenance_budget::GrantExhausted),
}
