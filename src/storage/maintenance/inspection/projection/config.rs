mod access;
mod field;
mod project;

pub(crate) use field::ConfigField;
pub(crate) use project::project_config;

use {
    crate::storage::locks::FixedFileStamp,
    crate::storage::maintenance::collection::budget::MemoryReservation,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct StringSpan {
    pub(crate) start: u64,
    pub(crate) end: u64,
    pub(crate) decoded_bytes: u64,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ScalarProjection {
    Missing,
    Null,
    String(StringSpan),
    Number { unsigned: Option<u64> },
    Other,
}

pub(crate) struct ConfigProjection {
    fields: [ScalarProjection; 5],
    pub(super) source: FixedFileStamp,
    fingerprint: [u8; 32],
    // Includes this fixed retained result, numeric parser and string decoder
    // stack scratch; scanner retains its separate floor in the SAME account.
    _floor: MemoryReservation,
}
