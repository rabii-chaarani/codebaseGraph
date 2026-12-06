//! Allocation-bounded JSON facts. Consumers validate schema and provenance.
mod input;
mod number;
mod scanner;
mod string;
mod value;

use sha2::Sha256;
use std::io;
use {
    crate::storage::maintenance::collection::budget::MemoryReservation,
    crate::storage::maintenance::collection::budget::ReservedBytes,
    crate::storage::maintenance::collection::budget::ResourceLimit,
};

// serde_json 1.0.150 defaults to 128 and rejects when decrement reaches zero.
// The ordinary artifact loader does not disable that recursion limit.
const MAX_CONTAINERS: usize = 127;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum JsonFailure {
    Resource(ResourceLimit),
    Io(io::ErrorKind),
    Malformed,
    LoaderDepthExceeded,
    OffsetOverflow,
}
impl From<ResourceLimit> for JsonFailure {
    fn from(value: ResourceLimit) -> Self {
        Self::Resource(value)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum TokenKind {
    ObjectStart,
    ObjectEnd,
    ArrayStart,
    ArrayEnd,
    String {
        key: bool,
        decoded_len: u64,
        decoded_sha256: [u8; 32],
        producer_escapes: bool,
    },
    Number,
    Bool(bool),
    Null,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct JsonToken {
    pub(crate) start: u64,
    pub(crate) end: u64,
    pub(crate) kind: TokenKind,
}

#[derive(Clone, Copy)]
enum Frame {
    ObjectFirst,
    ObjectKey,
    Colon,
    ObjectValue,
    ObjectNext,
    ArrayFirst,
    ArrayValue,
    ArrayNext,
}

pub(crate) struct MaintenanceJsonReader<R> {
    input: R,
    buffer: ReservedBytes,
    cursor: usize,
    filled: usize,
    offset: u64,
    frames: [Frame; MAX_CONTAINERS],
    depth: usize,
    started: bool,
    failed: bool,
    raw_hash: Sha256,
    compact_hash: Sha256,
    // Covers this reader's fixed state and bounded stack scratch, including R's
    // inline layout. R must not conceal an uncharged heap buffer/path allocation.
    _floor: MemoryReservation,
}

#[cfg(test)]
mod tests;
