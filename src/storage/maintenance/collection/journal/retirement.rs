mod decode;
mod encode;
mod scope;
mod stage;
mod tombstone;

use {
    crate::storage::locks::FileIdentity,
    crate::storage::maintenance::lifecycle::admission::RootOriginBinding,
};

/// Runtime journal facts stored in the prebound publication stream and slot.
/// The source epoch is immutable; slot generations are independent progress.
pub(crate) const RETIREMENT_FRAME_BYTES: usize = 512;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub(crate) enum RetirementStage {
    AppendIntent = 1,
    FrameReady = 2,
    Detached = 3,
    PayloadGone = 4,
    Done = 5,
    ResetIntent = 6,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct RetirementLeaf {
    pub(crate) stage: RetirementStage,
    pub(crate) source_epoch: u64,
    pub(crate) stage_generation: u64,
    pub(crate) stream_offset: u64,
    pub(crate) key: [u8; 32],
    pub(crate) directory: FileIdentity,
    pub(crate) payload: FileIdentity,
    pub(crate) receipt: FileIdentity,
    pub(crate) scope: RootOriginBinding,
    pub(crate) operation: [u8; 32],
    pub(crate) byte_len: u64,
    pub(crate) digest: [u8; 32],
    pub(crate) directory_created: bool,
    pub(crate) receipt_digest: [u8; 32],
    pub(crate) source_kind: u8,
    pub(crate) source_name: [u8; 134],
}
