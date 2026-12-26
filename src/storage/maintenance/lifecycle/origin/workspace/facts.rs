use crate::storage::locks::FileIdentity;
use crate::storage::maintenance::lifecycle::controls::WorkspaceOutputBinding;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum WorkspaceOriginPhase {
    Bound,
    Complete,
}
/// Decoder facts only; callers separately match every field against an actual
/// admitted workspace scope, output nonce, parent and receipt incarnation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct WorkspaceOriginFacts {
    pub(crate) directory: bool,
    pub(crate) control: bool,
    pub(crate) fifo: bool,
    pub(crate) intended_name: [u8; 255],
    pub(crate) intended_name_len: u8,
    pub(crate) binding: WorkspaceOutputBinding,
    pub(crate) receipt: FileIdentity,
    pub(crate) phase: WorkspaceOriginPhase,
    pub(crate) byte_len: u64,
    pub(crate) payload_sha256: [u8; 32],
}

mod build;
