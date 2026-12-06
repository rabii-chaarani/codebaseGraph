mod codec;
mod files;
mod history;
mod lease_scope;
mod observe;
mod phase;
mod restore;
mod scope;
mod scope_observation;
mod writer;

use {crate::storage::locks::FileIdentity, crate::storage::locks::FixedFileStamp};

pub(crate) use files::hash::hash_payload;
#[cfg(test)]
pub(crate) use observe::observe_artifact_origin;
pub(crate) use observe::{observe_artifact_origin_checked, observe_detached_artifact_origin};
pub(crate) use phase::OriginPhase;
pub(crate) use restore::observe_published_origin_without_payload;
pub(crate) use scope_observation::observe_artifact_root_scope;
pub(crate) use writer::OriginWriter;

pub(crate) const ORIGIN_NAME: &[u8] = b".entry-origin";
pub(crate) const PAYLOAD_NAME: &[u8] = b"partition.json";
pub(super) const FRAME: usize = 512;
const MAX_BYTES: usize = 4 * FRAME;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct OriginScope {
    pub(crate) root: FileIdentity,
    pub(crate) coordination: FileIdentity,
    pub(crate) cohort: FileIdentity,
    pub(crate) publication_binding: FileIdentity,
    pub(crate) selector: FileIdentity,
    pub(crate) incarnation: [u8; 32],
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct OriginFacts {
    pub(crate) scope: OriginScope,
    pub(crate) key: [u8; 32],
    pub(crate) operation_nonce: [u8; 32],
    pub(crate) directory: FileIdentity,
    pub(crate) payload: FileIdentity,
    pub(crate) receipt: FileIdentity,
    pub(crate) directory_created: bool,
    pub(crate) payload_created: bool,
    pub(crate) phase: OriginPhase,
    pub(crate) byte_len: u64,
    pub(crate) payload_sha256: [u8; 32],
    pub(crate) payload_nonce: [u8; 32],
    pub(crate) payload_stamp: Option<FixedFileStamp>,
    pub(crate) torn_tail: bool,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
// Fixed inline protocol/lease state: boxing would add a separately accounted allocation.
#[allow(clippy::large_enum_variant)]
pub(crate) enum OriginObservation {
    Missing,
    Unknown(&'static str),
    Observed(OriginFacts),
}
