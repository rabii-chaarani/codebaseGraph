//! Fixed prebound control records. Codecs produce facts, never ownership.
//! Commit and Intent occupy independent checksum/write regions; Intent retains
//! the complete next slot bytes so recovery never guesses from highest version.
use sha2::{Digest, Sha256};

mod binding;
mod creation;
mod publication;
mod records;
mod workspace;

pub(crate) use binding::PublisherBinding;
pub(in crate::storage) use creation::initialize_creation_controls;
pub(crate) use creation::{initialize_publication_controls, PublicationFactoryScratch};

use publication::read_exact_image;
pub(in crate::storage) use publication::try_begin_publication;
pub(crate) use publication::{
    try_begin_root_publication, PrimaryPublicationScratch, RootPublicationLease,
};
pub(crate) use records::commit::{decode_commit, encode_commit};
pub(crate) use records::intent::{decode_intent, encode_intent};
pub(crate) use records::recovery_step;
pub(crate) use records::slot::{decode_slot, encode_slot};
use workspace::binding::WorkspaceBinding;
use workspace::control::WorkspaceMetadataCreator;
pub(crate) use workspace::control::{WorkspaceControl, WorkspaceDisposition, WorkspacePhase};
use workspace::directory::WorkspaceDirectoryIncarnation;
use workspace::metadata::{validate_metadata_creators, workspace_metadata_seal};
pub(crate) use workspace::output::artifacts::WorkspaceCreatedDirectory;
#[cfg(unix)]
pub(crate) use workspace::output::artifacts::{workspace_fifo_pin_name, WorkspaceCreatedFifo};
pub(crate) use workspace::output::binding::WorkspaceOutputBinding;
pub(crate) use workspace::output::completed::WorkspaceCompletedOutput;
pub(crate) use workspace::output::file::WorkspaceOutputFile;
use workspace::output::lease::WorkspaceOutputLease;
pub(crate) use workspace::output::metadata::{
    WorkspaceControlFile, WorkspaceControlPublication, WorkspaceCreatedControl,
};
pub(crate) use workspace::output::name::workspace_origin_name;
use workspace::output::origin::create_workspace_origin;
pub(crate) use workspace::output::origin::{workspace_receipt_nonce, WorkspaceOriginFile};
pub(crate) use workspace::output::scope::WorkspaceOriginScope;
pub(crate) use workspace::registration::WorkspaceRegistration;
pub(crate) use workspace::startup::{workspace_retention_required, WorkspaceStartupBinding};
#[cfg(test)]
pub(crate) use workspace::terminal::prepare_terminal_workspace;
pub(crate) use workspace::terminal::{
    prepare_terminal_workspace_boxed, with_terminal_workspace, PreparedTerminalWorkspace,
    TerminalWorkspaceLease, WorkspaceRemovalScope,
};

pub(crate) const PAYLOAD_BYTES: usize = 2048;
pub(crate) const SLOT_BYTES: usize = 56 + PAYLOAD_BYTES + 32;
pub(crate) const COMMIT_BYTES: usize = 128;
pub(crate) const INTENT_BYTES: usize = 96 + SLOT_BYTES + 32;
pub(crate) const SELECTOR_BYTES: usize = COMMIT_BYTES + INTENT_BYTES;
const SLOT_MAGIC: &[u8; 8] = b"CGSLOT01";
const COMMIT_MAGIC: &[u8; 8] = b"CGCOMM01";
const INTENT_MAGIC: &[u8; 8] = b"CGINTN01";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ControlFailure {
    Size,
    Version,
    Checksum,
    Incarnation,
    Sequence,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct SlotFact {
    pub(crate) generation: u64,
    pub(crate) payload_len: usize,
    pub(crate) digest: [u8; 32],
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct CommitFact {
    pub(crate) generation: u64,
    pub(crate) active: usize,
    pub(crate) slot_digest: [u8; 32],
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct IntentFact {
    pub(crate) before: u64,
    pub(crate) after: u64,
    pub(crate) target: usize,
    pub(crate) slot_digest: [u8; 32],
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum RecoveryStep {
    Committed(CommitFact),
    RewriteIntendedSlot(IntentFact),
    CommitIntendedSlot(IntentFact),
    Unknown,
}
fn number(bytes: &[u8]) -> u64 {
    u64::from_le_bytes(bytes.try_into().expect("fixed codec field"))
}
fn finish(bytes: &mut [u8]) {
    let end = bytes.len() - 32;
    let digest = Sha256::digest(&bytes[..end]);
    bytes[end..].copy_from_slice(&digest);
}
#[cfg(test)]
mod tests;

pub(crate) const BINDING_BYTES: usize = 512;
pub(crate) const DATA_NAMES: [&[u8]; 2] = [b".publication.data0", b".publication.data1"];
pub(crate) const SELECTOR_NAME: &[u8] = b".publication.selector";
pub(crate) const STREAM_NAME: &[u8] = b".publication.stream";
pub(crate) const BINDING_NAME: &[u8] = b".publication.binding";
fn identity_into(bytes: &mut [u8], identity: crate::storage::locks::FileIdentity) {
    let (volume, index) = identity.fixed_words();
    bytes[..8].copy_from_slice(&volume.to_le_bytes());
    bytes[8..16].copy_from_slice(&index.to_le_bytes());
}
fn identity_from(bytes: &[u8]) -> crate::storage::locks::FileIdentity {
    crate::storage::locks::FileIdentity::from_fixed_words(
        number(&bytes[..8]),
        number(&bytes[8..16]),
    )
}
#[cfg(test)]
#[path = "controls/tests/factory_codec_tests.rs"]
mod factory_codec_tests;

#[cfg(test)]
#[path = "controls/tests/workspace_records.rs"]
mod workspace_record_tests;

fn invalid_control_io() -> std::io::Error {
    std::io::ErrorKind::InvalidData.into()
}

const ROOT_METADATA_NAMES: [&[u8]; 3] = [
    b"journal.json",
    b"cleanup-barrier.json",
    b".reference-scope.json",
];
const WORKSPACE_SCOPE_NAME: &[u8] = b".workspace.binding";
const WORKSPACE_DOMAIN_NAME: &[u8] = b".workspace.domain.json";
#[derive(serde::Serialize, serde::Deserialize)]
struct WorkspaceParentRecord {
    root: std::path::PathBuf,
    scope: WorkspaceBinding,
    scope_file: crate::storage::locks::FileIdentity,
}
fn terminal_invalid() -> crate::storage::locks::FixedControlError {
    crate::storage::locks::FixedControlError::Invalid(
        crate::storage::locks::FixedControlProblem::InvalidRecord,
    )
}
pub(crate) use workspace::output::completed::consumed::{JsonInput, StagingParent};
