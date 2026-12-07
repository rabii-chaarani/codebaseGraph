//! Candidate preparation owns advisory data only. Publication of journal
//! metadata and mutation of payloads require distinct retained admission guards.
mod advance;
mod artifact;
mod completion;
mod control;
mod finish;
mod key;
mod preparation;
mod terminal;

use terminal::output::prepare::prepare_terminal_output;
use terminal::output::work::TerminalWork;
#[cfg(test)]
use terminal::path::{find_workspace_parent, workspace_parent};
#[cfg(all(test, target_os = "macos"))]
use terminal::workspace_has_child_receipts;
use terminal::{prepare_terminal_candidate, terminal_work_address};

use crate::storage::inventory::MaintenanceTarget;
#[cfg(test)]
use crate::storage::maintenance::collection::budget::MutationGrant;
use crate::storage::maintenance::lifecycle::admission::PreparedTargetBinding;
use crate::storage::maintenance::lifecycle::ownership::ReferenceDomain;
pub(crate) use advance::advance_candidate;
#[cfg(test)]
use artifact::verify_stream;
use artifact::{prepare_artifact_candidate, stream_frame};
pub(crate) use completion::{
    prepare_generation_completion, GenerationCohortDone, PreparedGenerationCompletion,
};
pub(crate) use control::idle_control_cursor;
#[cfg(test)]
use control::Control;
pub(crate) use finish::finish_candidate;
use key::encode_key;
pub(crate) use preparation::{prepare_candidate_with_state, CandidatePreparationState};
use std::cell::RefCell;
use {
    crate::storage::locks, crate::storage::locks::FixedControlKind,
    crate::storage::locks::FixedFileStamp, crate::storage::locks::RootedDirectory,
};
use {
    crate::storage::maintenance::collection::budget::CleanupMemory,
    crate::storage::maintenance::collection::budget::MemoryBox,
    crate::storage::maintenance::collection::budget::MemoryReservation,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) struct CandidateReport {
    pub(crate) pending: bool,
    pub(crate) deferred: bool,
    pub(crate) unknown: bool,
    pub(crate) observations_complete: bool,
    pub(crate) checked_categories: u8,
    pub(crate) inspected_entries: u64,
    pub(crate) mutated_entries: u64,
    pub(crate) reclaimed_entries: u64,
    /// Logical length of reclaimed regular files; never an allocated-byte claim.
    pub(crate) reclaimed_bytes: u64,
    pub(crate) reclaimed_allocated_bytes: Option<u64>,
    pub(crate) reasons: u64,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum CandidateError {
    ResourceLimit,
    Io(std::io::ErrorKind),
    Stale,
    InvalidEvidence,
    Cancelled,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum CandidateStatus {
    Complete,
    Pending,
    Deferred,
    NeedsDisposal,
}
#[derive(Debug, Clone, Copy)]
pub(crate) struct CandidateAdvance {
    pub(crate) status: CandidateStatus,
    pub(crate) report: CandidateReport,
}
pub(crate) fn candidate_reason(bit: u8) -> Option<&'static str> {
    Some(match bit {
        0 => "unknown_program_origin",
        1 => "reference_in_use",
        2 => "maintenance_admission_busy",
        3 => "legacy_quiescence_required",
        4 => "needs_recovery",
        5 => "source_changed",
        6 => "resource_limit",
        7 => "retirement_in_progress",
        8 => "permission_denied",
        9 => "unsupported_layout",
        10 => "new_direct_active",
        11 => "cancelled",
        12 => "cleanup_io_error",
        _ => return None,
    })
}
fn io(error: std::io::Error) -> CandidateError {
    #[cfg(test)]
    if std::env::var_os("CGRAPH_CLEANUP_TRACE").is_some() {
        eprintln!("cleanup candidate filesystem error: {error:?}");
    }
    CandidateError::Io(error.kind())
}
fn evidence(error: crate::error::NativeError) -> CandidateError {
    match error {
        crate::error::NativeError::Io(error) => io(error),
        crate::error::NativeError::SourceChanged { .. } => CandidateError::Stale,
        _ => CandidateError::InvalidEvidence,
    }
}
fn admission(error: locks::FixedControlError) -> CandidateError {
    #[cfg(test)]
    if std::env::var_os("CGRAPH_CLEANUP_TRACE").is_some() {
        eprintln!("cleanup admission rejected: {error:?}");
    }
    match error {
        locks::FixedControlError::Io(error) => io(error),
        locks::FixedControlError::Resource(_) => CandidateError::ResourceLimit,
        _ => CandidateError::Stale,
    }
}

/// Bulk owners remain off the mutation stack. The hot callback borrows these
/// charged frames; dropping it releases only a RefCell borrow, never the work.
pub(crate) struct PreparedCandidate {
    _binding: MemoryBox<PreparedTargetBinding>,
    work: RefCell<MemoryBox<Work>>,
    report: CandidateReport,
    _floor: MemoryReservation,
}
struct PreparedAppend {
    offset: u64,
    frame: [u8; 512],
}
enum Work {
    Scheduled {
        metadata:
            MemoryBox<crate::storage::maintenance::lifecycle::admission::PreparedPrivateMetadata>,
        update: MemoryBox<crate::storage::maintenance::lifecycle::admission::PreparedControlUpdate>,
        inner: MemoryBox<Work>,
    },
    Legacy(MemoryBox<crate::storage::maintenance::legacy::engine::LegacyWork>),
    Generation(
        MemoryBox<crate::storage::maintenance::collection::generation_engine::GenerationWork>,
    ),
    Backup(MemoryBox<crate::storage::maintenance::collection::backup::BackupWork>),
    Terminal(MemoryBox<TerminalWork>),
    WorkspaceRoot {
        terminal: Option<
            MemoryBox<crate::storage::maintenance::lifecycle::controls::PreparedTerminalWorkspace>,
        >,
        removal: MemoryBox<
            crate::storage::maintenance::lifecycle::workspace_gate::PreparedWorkspaceRemoval,
        >,
    },
    Metadata {
        prepared:
            MemoryBox<crate::storage::maintenance::lifecycle::admission::PreparedPrivateMetadata>,
        update: MemoryBox<crate::storage::maintenance::lifecycle::admission::PreparedControlUpdate>,
        append: Option<PreparedAppend>,
        reset: Option<u64>,
    },
    Leaf {
        ready: MemoryBox<crate::storage::maintenance::lifecycle::admission::PreparedCanonical>,
        leaf: crate::storage::maintenance::collection::journal::RetirementLeaf,
        stamp: FixedFileStamp,
        stream_stamp: FixedFileStamp,
        held_file: Option<std::fs::File>,
        payload_nonce: Option<[u8; 32]>,
        post_rename: Option<FixedFileStamp>,
        action: LeafAction,
    },
}
#[derive(Clone, Copy)]
enum LeafAction {
    Detach,
    UnlinkPayload,
    UnlinkReceipt,
}
pub(crate) struct CandidateHotFrame<'a> {
    prepared: &'a PreparedCandidate,
}
impl PreparedCandidate {
    pub(crate) fn borrow_hot_frame(&self) -> CandidateHotFrame<'_> {
        CandidateHotFrame { prepared: self }
    }
    /// The scheduler must retain a pending one-shot confirmation through
    /// unrelated modern housekeeping. Legacy enrollment variants opt in here.
    pub(crate) fn requires_legacy_confirmation(&self) -> bool {
        let work = self.work.borrow();
        let selected = match &**work {
            Work::Scheduled { inner, .. } => &**inner,
            other => other,
        };
        match selected {
            Work::Legacy(work) => work.requires_legacy_confirmation(),
            Work::Generation(work) => work.requires_legacy_confirmation(),
            _ => false,
        }
    }
}
fn deferred(report: &mut CandidateReport, bit: u8) {
    report.pending = true;
    report.deferred = true;
    report.reasons |= 1u64 << bit;
}
fn reference(
    error: crate::storage::maintenance::collection::references::ReferenceIssue,
) -> CandidateError {
    use crate::storage::maintenance::collection::references::ReferenceIssue as R;
    match error {
        R::ResourceLimit(_) => CandidateError::ResourceLimit,
        R::Io(k) => CandidateError::Io(k),
        R::Stale => CandidateError::Stale,
        R::Cancelled => CandidateError::Cancelled,
        R::Unknown => CandidateError::InvalidEvidence,
    }
}
fn absent(error: &std::io::Error) -> bool {
    error.kind() == std::io::ErrorKind::NotFound
}
#[inline(never)]
fn boxed_canonical(
    target: &MaintenanceTarget,
    domain: &ReferenceDomain,
    expected: &crate::storage::maintenance::lifecycle::ownership::ReferenceEpoch,
    memory: &CleanupMemory,
) -> Result<
    MemoryBox<crate::storage::maintenance::lifecycle::admission::PreparedCanonical>,
    CandidateError,
> {
    let value = crate::storage::maintenance::lifecycle::admission::prepare_canonical(
        target, domain, expected, memory,
    )
    .map_err(admission)?;
    MemoryBox::new(value, memory).map_err(|_| CandidateError::ResourceLimit)
}
#[inline(never)]
fn boxed_metadata(
    target: &MaintenanceTarget,
    scope: &crate::storage::maintenance::lifecycle::admission::RootOriginBinding,
    memory: &CleanupMemory,
) -> Result<
    MemoryBox<crate::storage::maintenance::lifecycle::admission::PreparedPrivateMetadata>,
    CandidateError,
> {
    let value = crate::storage::maintenance::lifecycle::admission::prepare_private_metadata(
        target, scope, memory,
    )
    .map_err(admission)?;
    MemoryBox::new(value, memory).map_err(|_| CandidateError::ResourceLimit)
}
#[cfg(all(test, debug_assertions))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum CandidateFault {
    AfterDetach,
    AfterPayloadUnlink,
    DuringPreparation,
}
#[cfg(all(test, debug_assertions))]
pub(crate) use fault::{arm_candidate_fault, arm_preparation_pause, CandidateFaultGuard};
#[cfg(all(test, debug_assertions))]
#[path = "candidate/tests/fault.rs"]
mod fault;
#[cfg(test)]
mod tests;

/// Membership in a durably completed rooted R4 cohort. Fields stay private to
/// the actual stream publisher/selector; decoding an association or certificate
/// independently cannot construct this token.
pub(crate) use crate::storage::maintenance::legacy::engine::LegacyStagingCohortLeaf;
