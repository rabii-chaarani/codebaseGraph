//! Replacement-backup recovery facts and single-leaf effects. Journal ownership
//! and durable intent belong to the candidate engine, never to this adapter.
use crate::storage::maintenance::legacy::association::LegacyAssociation;
#[cfg(test)]
use sha2::{Digest, Sha256};
use std::fs::File;
use std::io;
use {
    crate::storage::locks::FileIdentity, crate::storage::locks::FixedControlKind,
    crate::storage::locks::FixedFileStamp, crate::storage::locks::RootedDirectory,
};
use {
    crate::storage::maintenance::collection::budget::CleanupMemory,
    crate::storage::maintenance::collection::budget::MemoryReservation,
    crate::storage::maintenance::collection::budget::MutationGrant,
};
use {
    crate::storage::maintenance::lifecycle::ownership::expected_reference_current,
    crate::storage::maintenance::lifecycle::ownership::ReferenceDomain,
    crate::storage::maintenance::lifecycle::ownership::ReferenceEpoch,
};

mod address;
mod discovery;
mod effects;
mod issue;
mod preparation;
mod recovery;
mod source;

pub(crate) use address::BackupAddress;
pub(crate) use discovery::select_missing_backup;
pub(crate) use effects::finish_work;
use issue::{changed, fixed_issue};
pub(crate) use preparation::prepare_work;
pub(crate) use recovery::control::is_backup_payload;
#[cfg(test)]
use recovery::prefix::retained_prefix_len;
use recovery::{
    control::{boxed_restore_control, control_work},
    marker::{creator, marker_wire, only_origin, MARKER},
    payload::verify_digest,
    prefix::{association_prefix_digest, verify_backup_prefix},
};
pub(crate) use source::{
    current::open_current_source,
    selected::{prepare_backup, BackupSource},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum BackupIssue {
    Unknown,
    Changed,
    ResourceLimit,
    Cancelled,
    Io(io::ErrorKind),
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct BackupPlan {
    pub(crate) address: BackupAddress,
    pub(crate) root: FileIdentity,
    pub(crate) shard: FileIdentity,
    pub(crate) source: FileIdentity,
    pub(crate) payload: FixedFileStamp,
    pub(crate) payload_sha256: [u8; 32],
    pub(crate) source_epoch: u64,
}

/// Entirely advisory, thread-local and accounted. The completed association is
/// the opaque full native/manifest/cache join, including selected LoaderUsable;
/// it cannot be replaced with a schema boolean or a backup-name inference.
/// Its one selected-payload validation already happened in the association job.
pub(crate) struct PreparedBackup {
    association: LegacyAssociation,
    _database: File,
    _manifest: File,
    _root: RootedDirectory,
    _shard: RootedDirectory,
    _source: RootedDirectory,
    _payload: File,
    plan: BackupPlan,
    _floor: MemoryReservation,
}

#[cfg(test)]
mod tests;

use crate::storage::inventory::MaintenanceTarget;
use crate::storage::maintenance::collection::budget::MemoryBox;
use crate::storage::maintenance::collection::candidate::CandidateReport;
use crate::storage::maintenance::collection::journal::BackupRestoreRecord;
use {crate::storage::locks::FixedControlError, crate::storage::locks::FixedControlProblem};
use {
    crate::storage::maintenance::lifecycle::admission,
    crate::storage::maintenance::lifecycle::admission::PreparedCanonical,
    crate::storage::maintenance::lifecycle::admission::PreparedControlUpdate,
    crate::storage::maintenance::lifecycle::admission::PreparedPrivateMetadata,
    crate::storage::maintenance::lifecycle::admission::PreparedTargetBinding,
};
const SAVED_CURSOR_BYTES: usize = crate::storage::maintenance::CURSOR_BYTES;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct RetainedAssociationPrefix {
    len: u64,
    digest: [u8; 32],
}
#[derive(Clone, Copy)]
struct RestoreControl {
    cursor: [u8; SAVED_CURSOR_BYTES],
    record: BackupRestoreRecord,
    database: FixedFileStamp,
    manifest: FixedFileStamp,
    association: [u8; 32],
    epoch: u64,
    source_receipt: Option<FixedFileStamp>,
    prefix: Option<RetainedAssociationPrefix>,
}
/// Warm state is advisory. Durable control and the actual fresh creator marker
/// determine restart behavior; dropping this state cannot authorize adoption.
#[derive(Default)]
pub(crate) struct BackupPreparationState {
    certified: Option<MemoryBox<PreparedBackup>>,
    created: Option<CreatedDestination>,
    selected: crate::storage::maintenance::legacy::association::SelectedBackupAssociationState,
    address: Option<BackupAddress>,
}
struct CreatedDestination {
    directory: FileIdentity,
    epoch: u64,
    marker: FixedFileStamp,
}
enum BackupAction {
    PreparationPending,
    Association {
        step:
            MemoryBox<crate::storage::maintenance::legacy::stream::step::PreparedLegacyStreamStep>,
        committed: MemoryBox<
            Option<crate::storage::maintenance::legacy::stream::step::CommittedLegacyStreamStep>,
        >,
    },
    Control {
        metadata: MemoryBox<PreparedPrivateMetadata>,
        update: MemoryBox<PreparedControlUpdate>,
        reset_stream: Option<u64>,
    },
    Create(effects::create::Create),
    Restore(effects::transport::Move),
    CleanupSource(effects::cleanup::Cleanup),
}
pub(crate) struct BackupWork {
    action: BackupAction,
    unknown: bool,
}
#[cfg(all(test, debug_assertions))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum BackupFault {
    AfterCreatorSync,
    AfterPayloadRestore,
}
#[cfg(all(test, debug_assertions))]
pub(crate) use fault::arm_backup_fault;
#[cfg(all(test, debug_assertions))]
#[path = "backup/tests/fault.rs"]
mod fault;

#[cfg(all(test, debug_assertions))]
pub(crate) use tests::stage::backup_control_stage_for_test;

#[cfg(test)]
#[path = "backup/tests/retained_prefix_tests.rs"]
mod retained_prefix_tests;
