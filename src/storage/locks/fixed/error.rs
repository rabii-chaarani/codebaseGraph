mod conversion;
mod display;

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
    Resource(crate::storage::maintenance::collection::budget::ResourceLimit),
    Grant(crate::storage::maintenance::collection::budget::GrantExhausted),
}
