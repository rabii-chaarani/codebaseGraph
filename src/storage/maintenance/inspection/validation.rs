//! Pure validation facts. Nothing here constructs ownership, loader usability,
//! publication or deletion authority. Sources must remain immutable per replay.
mod artifact;
#[cfg(test)]
#[path = "validation/tests/borrowed_file.rs"]
mod borrowed_file;
#[cfg(test)]
pub(crate) use borrowed_file::BorrowedFileSource;
mod issue;
mod join;
mod key;
mod number;
mod slice;
mod span_reader;

pub(crate) use artifact::{scan_artifact, wire_checksum_matches};
#[cfg(test)]
use join::join_inner;
pub(crate) use join::{join_raw_rows, join_selected_witnesses};
use key::{
    compare::compare,
    decoder::json::Decoded,
    hash::partition_id_matches,
    producer::{canonical::producer_string, literal::equals},
};
pub(crate) use key::{
    compare::{compare_decoded_spans, compare_encoded_keys, compare_native_json},
    copy::copy_decoded_key,
    hash::{key_sha1_prefix20, key_stream_hash},
};
pub(crate) use number::number_facts;
use span_reader::SpanReader;

#[cfg(test)]
use sha2::{Digest, Sha256};
use std::cmp::Ordering;
#[cfg(test)]
use std::fs::File;
use std::io;
use {
    crate::storage::maintenance::collection::budget::CleanupMemory,
    crate::storage::maintenance::collection::budget::MemoryReservation,
    crate::storage::maintenance::collection::budget::ReservedBytes,
    crate::storage::maintenance::collection::budget::ResourceLimit,
};
use {
    crate::storage::maintenance::collection::json::JsonFailure,
    crate::storage::maintenance::collection::json::JsonToken,
    crate::storage::maintenance::collection::json::MaintenanceJsonReader,
    crate::storage::maintenance::collection::json::TokenKind,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ValidationIssue {
    Resource(ResourceLimit),
    Json(JsonFailure),
    InvalidSpan,
    Schema,
    NonProducer,
    Numeric,
    RawRowsDiffer,
    Overflow,
    Io(io::ErrorKind),
    #[cfg(not(any(unix, windows)))]
    UnsupportedPositionedRead,
}
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct Span {
    pub(crate) start: u64,
    pub(crate) end: u64,
}
impl Span {
    fn len(self) -> Result<u64, ValidationIssue> {
        self.end
            .checked_sub(self.start)
            .ok_or(ValidationIssue::InvalidSpan)
    }
}

/// Read-only random access. Any backing buffers are the caller's responsibility
/// in the SAME account; this interface never owns/copies a whole source.
pub(crate) trait ByteSource {
    fn len(&self) -> u64;
    fn read_at(&self, offset: u64, output: &mut [u8]) -> Result<usize, ValidationIssue>;
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum KeyEncoding {
    NativeUtf8,
    JsonDecoded,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum NumberKind {
    F64,
    Value,
    I64,
    U64,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct NumberFacts {
    pub(crate) typed: bool,
    pub(crate) stable: bool,
}
#[derive(Debug, Clone, Copy)]
pub(crate) enum JoinKind {
    Raw { ordinal: u64, kind: Span },
    DeclaredId,
    DeclaredType { kind: Span },
    UniqueKey,
}
#[derive(Debug, Clone, Copy)]
pub(crate) struct JoinEvent {
    pub(crate) domain: u64,
    pub(crate) id: Span,
    pub(crate) kind: JoinKind,
}
/// Domain 0=nodes,1=edges; >=2 is a separate metadata-object key namespace.
pub(crate) trait ReplayEvents: ByteSource {
    fn replay(
        &self,
        memory: &CleanupMemory,
        emit: &mut dyn FnMut(JoinEvent) -> Result<(), ValidationIssue>,
    ) -> Result<(), ValidationIssue>;
}
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct RawRowsMatch {
    pub(crate) passes: u64,
    pub(crate) events: u64,
    pub(crate) collision_batches: u64,
    pub(crate) lookup_probes: u64,
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct ArtifactFacts {
    pub(crate) key: [u8; 32],
    pub(crate) payload_digest: [u8; 32],
    pub(crate) partition: Span,
    pub(crate) producer_tokens: bool,
    pub(crate) typed_numbers: bool,
    pub(crate) stable_numbers: bool,
    /// Independent ordering fact: later loader compatibility must consult the
    /// actual resolved serde_json Map backend, not infer it from Cargo.lock.
    pub(crate) metadata_keys_sorted: bool,
    pub(crate) declared_nodes: u64,
    pub(crate) declared_edges: u64,
    pub(crate) actual_nodes: u64,
    pub(crate) actual_edges: u64,
    pub(crate) path: Span,
    pub(crate) partition_id: Span,
}
/// Replayable, borrowed source adapter. Facts and join results are intentionally
/// separate, and neither is a LoaderUsable or origin capability.
pub(crate) struct ArtifactEvents<'a, S: ?Sized> {
    pub(crate) source: &'a S,
}
/// Fixed, caller-owned key addresses (including source incarnation) only. A
/// replay must include every expected/native selected ID, including extras.
#[derive(Debug, Clone, Copy)]
pub(crate) struct WitnessEvent<K: Copy> {
    pub(crate) domain: u64,
    pub(crate) native: bool,
    /// Producer source order; lowest nonempty field wins independently.
    pub(crate) ordinal: u64,
    pub(crate) fields: [Option<K>; 5],
}
pub(crate) trait ReplayWitnesses {
    type Key: Copy;
    /// Validate each complete row/key before emission, including later
    /// duplicate fields that FIRSTNONEMPTY will not retain.
    fn replay(
        &self,
        memory: &CleanupMemory,
        emit: &mut dyn FnMut(WitnessEvent<Self::Key>) -> Result<(), ValidationIssue>,
    ) -> Result<(), ValidationIssue>;
    /// Validate complete decoded keys, including suffixes, in all three calls.
    /// Reopening must check the captured incarnation, never refresh its stamp.
    fn hash(
        &self,
        key: Self::Key,
        domain: u64,
        memory: &CleanupMemory,
    ) -> Result<[u8; 32], ValidationIssue>;
    fn compare(
        &self,
        left: Self::Key,
        right: Self::Key,
        memory: &CleanupMemory,
    ) -> Result<Ordering, ValidationIssue>;
    fn empty(&self, key: Self::Key, memory: &CleanupMemory) -> Result<bool, ValidationIssue>;
}
#[cfg(test)]
mod tests;

#[cfg(test)]
#[path = "validation/tests/witness_tests.rs"]
mod witness_tests;

#[cfg(test)]
#[path = "validation/tests/witness_large_tests.rs"]
mod witness_large_tests;

#[cfg(test)]
#[path = "validation/tests/projected_key_tests.rs"]
mod projected_key_tests;

#[cfg(test)]
#[path = "validation/tests/encoded_key_comparison_tests.rs"]
mod encoded_key_comparison_tests;
