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

use terminal::{
    find_workspace_parent, prepare_terminal_candidate, terminal_work_address,
    workspace_has_child_receipts, workspace_parent, WorkspaceParentPath,
};

use crate::storage::inventory::MaintenanceTarget;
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
use key::{encode_key, lower_hex};
pub(crate) use preparation::{prepare_candidate_with_state, CandidatePreparationState};
use sha2::{Digest, Sha256};
use std::cell::RefCell;
use std::io::Read;
use {
    crate::storage::locks, crate::storage::locks::FixedControlKind,
    crate::storage::locks::FixedFileStamp, crate::storage::locks::RootedDirectory,
};
use {
    crate::storage::maintenance::collection::budget::CleanupMemory,
    crate::storage::maintenance::collection::budget::MemoryBox,
    crate::storage::maintenance::collection::budget::MemoryReservation,
    crate::storage::maintenance::collection::budget::MutationGrant,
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

// A workspace output's genuine origin record is its prebound, same-root
// retirement journal. No new namespace or directory is adopted as owned.
const WORKSPACE_RETIRE_BYTES: usize = 512;
struct TerminalWork {
    ready: MemoryBox<crate::storage::maintenance::lifecycle::controls::PreparedTerminalWorkspace>,
    scope: crate::storage::maintenance::lifecycle::controls::WorkspaceOriginScope,
    parent: MemoryBox<WorkspaceParentPath>,
    origin: crate::storage::maintenance::lifecycle::origin::WorkspaceOriginFacts,
    receipt_name: [u8; 64],
    source_name: [u8; 255],
    source_name_len: u8,
    receipt_only: bool,
    root_metadata_receipt: bool,
    receipt_stamp: FixedFileStamp,
    receipt_nonce: [u8; 32],
    receipt_length: u64,
    append_offset: u64,
    prefix_length: usize,
    prefix_digest: [u8; 32],
    payload_stamp: Option<FixedFileStamp>,
    payload_digest: [u8; 32],
    payload_length: u64,
    stage: u8,
    frame: [u8; WORKSPACE_RETIRE_BYTES],
    held_payload: Option<std::fs::File>,
}
fn workspace_scope_matches(
    f: &crate::storage::maintenance::lifecycle::origin::WorkspaceOriginFacts,
    s: crate::storage::maintenance::lifecycle::controls::WorkspaceOriginScope,
) -> bool {
    let b = f.binding;
    b.root == s.root
        && b.coordination == s.coordination
        && b.registration == s.registration
        && b.publication_binding == s.publication_binding
        && b.incarnation == s.incarnation
        && b.registry == s.registry
}
fn workspace_retire_frame(
    work: &TerminalWork,
    stage: u8,
    source: u64,
    admission_epoch: u64,
) -> [u8; WORKSPACE_RETIRE_BYTES] {
    let mut b = [0; WORKSPACE_RETIRE_BYTES];
    b[..8].copy_from_slice(b"CGWRET01");
    b[8] = stage;
    b[16..24].copy_from_slice(&source.to_le_bytes());
    b[24..32].copy_from_slice(&admission_epoch.to_le_bytes());
    b[32..40].copy_from_slice(&(work.prefix_length as u64).to_le_bytes());
    b[40..72].copy_from_slice(&work.prefix_digest);
    if let Some(stamp) = work.payload_stamp {
        stamp.encode_checkpoint((&mut b[72..152]).try_into().unwrap());
    }
    b[152..160].copy_from_slice(&work.payload_length.to_le_bytes());
    b[160..192].copy_from_slice(&work.payload_digest);
    b[192..224].copy_from_slice(&work.origin.binding.operation);
    for (at, id) in [(224, work.scope.root), (240, work.origin.receipt)] {
        let (a, c) = id.fixed_words();
        b[at..at + 8].copy_from_slice(&a.to_le_bytes());
        b[at + 8..at + 16].copy_from_slice(&c.to_le_bytes());
    }
    b[256] = u8::from(work.origin.directory);
    let sha = Sha256::digest(&b[..480]);
    b[480..].copy_from_slice(&sha);
    b
}
fn workspace_frame_valid(b: &[u8; 512], work: &TerminalWork, stage: u8) -> bool {
    &b[..8] == b"CGWRET01"
        && b[8] == stage
        && b[9..16].iter().all(|x| *x == 0)
        && b[32..72] == workspace_retire_frame(work, stage, 0, 0)[32..72]
        && b[192..257] == workspace_retire_frame(work, stage, 0, 0)[192..257]
        && b[257..480].iter().all(|x| *x == 0)
        && b[480..] == Sha256::digest(&b[..480])[..]
}
fn prepare_terminal_output(
    ready: MemoryBox<crate::storage::maintenance::lifecycle::controls::PreparedTerminalWorkspace>,
    memory: &CleanupMemory,
    cancel: &dyn Fn() -> bool,
    report: &mut CandidateReport,
) -> Result<Option<MemoryBox<TerminalWork>>, CandidateError> {
    let scope = ready.origin_scope();
    let root = RootedDirectory::open_readonly_root(ready.root(), scope.root).map_err(io)?;
    let registry = root
        .open_directory_readonly(b".workspace-origins")
        .map_err(io)?;
    if registry.identity() != scope.registry {
        return Err(CandidateError::Stale);
    }
    let mut name = [0; 64];
    let mut found = false;
    let mut scratch = [0; 4096];
    for want_directory in [false, true] {
        registry
            .visit_entries(&mut scratch, &mut |entry| {
                if cancel() {
                    return Err(std::io::ErrorKind::Interrupted.into());
                }
                if entry.len() == 64 && lower_hex(entry) && (!found || entry < &name) {
                    let Ok(file) = registry.open_readonly_file(entry) else {
                        return Ok(());
                    };
                    let Ok(stamp) = FixedFileStamp::capture(&file, FixedControlKind::File) else {
                        return Ok(());
                    };
                    let mut bound = [0; 1024];
                    if locks::read_fixed_range(&file, 0, &mut bound).is_err() {
                        return Ok(());
                    }
                    let Ok(fact) = crate::storage::maintenance::lifecycle::origin::decode_workspace_output_origin(
                        &bound,
                        stamp.identity(),
                        None,
                        memory,
                    ) else {
                        return Ok(());
                    };
                    let receipt_nonce = crate::storage::maintenance::lifecycle::controls::workspace_receipt_nonce(
                        fact.binding.incarnation,
                        fact.binding.parent,
                        fact.binding.output,
                        fact.binding.operation,
                    );
                    if locks::created_file_nonce(&file)? != Some(receipt_nonce) {
                        report.unknown = true;
                        return Ok(());
                    }
                    if fact.directory != want_directory
                        || !workspace_scope_matches(&fact, scope)
                        || crate::storage::maintenance::lifecycle::controls::workspace_origin_name(
                            &fact.binding.incarnation,
                            fact.binding.parent,
                            fact.binding.output,
                            &fact.binding.operation,
                        ) != entry
                    {
                        return Ok(());
                    }
                    if fact.directory {
                        let Ok(Some(path)) =
                            find_workspace_parent(&root, fact.binding.parent, memory, cancel)
                        else {
                            return Ok(());
                        };
                        let Ok(parent) = workspace_parent(&root, &path) else {
                            return Ok(());
                        };
                        let p = parent.as_ref().unwrap_or(&root);
                        match p.open_directory_readonly(
                            &fact.binding.name[..fact.binding.name_len as usize],
                        ) {
                            Ok(directory) => {
                                if directory.identity() != fact.binding.output {
                                    return Ok(());
                                }
                                // Children keep their parent until their own
                                // retirement receipts have also been consumed.
                                // Otherwise a restart cannot resolve the parent
                                // identity of a child already removed from disk.
                                if workspace_has_child_receipts(
                                    &registry,
                                    directory.identity(),
                                    scope,
                                    memory,
                                    cancel,
                                )
                                .map_err(|_| std::io::ErrorKind::InvalidData)?
                                {
                                    return Ok(());
                                }
                                let mut contents = [0; 4096];
                                let mut empty = true;
                                directory.visit_entries(&mut contents, &mut |name| {
                                    if cancel() {
                                        return Err(std::io::ErrorKind::Interrupted.into());
                                    }
                                    if name != b"." && name != b".." {
                                        empty = false
                                    }
                                    Ok(())
                                })?;
                                if !empty {
                                    return Ok(());
                                }
                            }
                            Err(e) if absent(&e) => {
                                if file.metadata()?.len() == 1024 {
                                    return Ok(());
                                }
                            }
                            Err(_) => return Ok(()),
                        }
                    }
                    name.copy_from_slice(entry);
                    found = true;
                }
                Ok(())
            })
            .map_err(io)?;
        if found {
            break;
        }
    }
    if !found {
        return Ok(None);
    }
    let mut receipt = registry.open_readonly_file(&name).map_err(io)?;
    let receipt_stamp =
        FixedFileStamp::capture(&receipt, FixedControlKind::File).map_err(admission)?;
    let _scratch = memory
        .reserve(4096 + std::mem::size_of::<TerminalWork>())
        .map_err(|_| CandidateError::ResourceLimit)?;
    let mut bytes = [0; 4096];
    let n = receipt.read(&mut bytes).map_err(io)?;
    if n != receipt.metadata().map_err(io)?.len() as usize || n < 1024 {
        return Ok(None);
    }
    let prefix_len = if n >= 2048 && &bytes[1024..1032] == b"CGWOUT01" {
        2048
    } else {
        1024
    };
    let origin =
        match crate::storage::maintenance::lifecycle::origin::decode_workspace_output_origin(
            &bytes[..1024],
            receipt_stamp.identity(),
            None,
            memory,
        ) {
            Ok(f) if workspace_scope_matches(&f, scope) => f,
            _ => {
                report.unknown = true;
                return Ok(None);
            }
        };
    let receipt_nonce = crate::storage::maintenance::lifecycle::controls::workspace_receipt_nonce(
        origin.binding.incarnation,
        origin.binding.parent,
        origin.binding.output,
        origin.binding.operation,
    );
    if locks::created_file_nonce(&receipt).map_err(io)? != Some(receipt_nonce) {
        report.unknown = true;
        return Ok(None);
    }
    let Some(parent) = find_workspace_parent(&root, origin.binding.parent, memory, cancel)? else {
        return Ok(None);
    };
    let parent_dir = workspace_parent(&root, &parent).map_err(io)?;
    let parent_ref = parent_dir.as_ref().unwrap_or(&root);
    let mut source_name = origin.binding.name;
    let mut source_name_len = origin.binding.name_len;
    let mut receipt_only = false;
    let root_metadata_receipt = workspace_registered_metadata(&origin, &ready);
    if origin.control {
        let mut matched = false;
        for name in [
            &origin.binding.name[..origin.binding.name_len as usize],
            &origin.intended_name[..origin.intended_name_len as usize],
        ] {
            if workspace_file_matches(
                parent_ref,
                name,
                origin.binding.output,
                origin.binding.operation,
            )
            .map_err(io)?
            {
                source_name = [0; 255];
                source_name[..name.len()].copy_from_slice(name);
                source_name_len = name.len() as u8;
                matched = true;
                break;
            }
        }
        // A detached control has neither public alias. Its existing intent
        // still governs the private payload and subsequent removal frames.
        // Only a never-started, already-consumed output is receipt-only.
        receipt_only = (!matched && n == prefix_len) || root_metadata_receipt;
    }
    let output_name = &source_name[..source_name_len as usize];
    let tombstone = workspace_tombstone(origin.binding.operation);
    let mut held = if receipt_only {
        None
    } else if origin.fifo {
        #[cfg(unix)]
        {
            let pin = crate::storage::maintenance::lifecycle::controls::workspace_fifo_pin_name(
                &origin.binding,
            );
            match registry
                .open_pinned_fifo(&pin, origin.binding.output, 2)
                .or_else(|_| registry.open_pinned_fifo(&pin, origin.binding.output, 1))
            {
                Ok(file) => Some(file),
                Err(error) if absent(&error) => None,
                Err(error) => return Err(io(error)),
            }
        }
        #[cfg(not(unix))]
        {
            return Ok(None);
        }
    } else if origin.directory {
        match parent_ref.open_directory_readonly(output_name) {
            Ok(dir) => Some(dir.pin_handle().map_err(io)?),
            Err(e) if absent(&e) => None,
            Err(e) => return Err(io(e)),
        }
    } else {
        match root.open_readonly_file(&tombstone) {
            Ok(f) => {
                // A replacement at the original name is foreign to this retired
                // incarnation. Preserve it; it cannot replace the private proof.
                Some(f)
            }
            Err(e) if absent(&e) => match parent_ref.open_readonly_file(output_name) {
                Ok(f) => Some(f),
                Err(e) if absent(&e) => None,
                Err(e) => return Err(io(e)),
            },
            Err(e) => return Err(io(e)),
        }
    };
    if !origin.directory && !origin.fifo && !origin.control {
        if let Some(file) = &held {
            if locks::file_identity(file).map_err(evidence)? != origin.binding.output
                || locks::created_file_nonce(file).map_err(io)? != Some(origin.binding.operation)
            {
                // An unrelated replacement does not become this receipt's
                // payload. Retain that file and dispose only our old receipt.
                report.unknown = true;
                held = None;
            }
        }
    }
    let (stamp, length, digest) = if origin.fifo {
        (None, 0, [0; 32])
    } else if let Some(file) = &mut held {
        let stamp = FixedFileStamp::capture(
            file,
            if origin.directory {
                FixedControlKind::Directory
            } else {
                FixedControlKind::File
            },
        )
        .map_err(admission)?;
        if stamp.identity() != origin.binding.output
            || locks::created_file_nonce(file).map_err(io)? != Some(origin.binding.operation)
        {
            return Ok(None);
        }
        let mut hash = Sha256::new();
        let mut length = 0u64;
        let mut buffer = [0; 8192];
        if !origin.directory {
            loop {
                if cancel() {
                    return Err(CandidateError::Cancelled);
                }
                let n = file.read(&mut buffer).map_err(io)?;
                if n == 0 {
                    break;
                }
                length = length
                    .checked_add(n as u64)
                    .ok_or(CandidateError::InvalidEvidence)?;
                hash.update(&buffer[..n]);
            }
        }
        stamp.recheck(file).map_err(admission)?;
        (Some(stamp), length, hash.finalize().into())
    } else {
        (None, 0, [0; 32])
    };
    // Completed origin always checks the selected actual payload. If it is
    // already gone, the intact retirement journal below supplies exact facts.
    let full_origin = if held.is_some() && !origin.directory && !origin.fifo {
        crate::storage::maintenance::lifecycle::origin::decode_workspace_output_origin(
            &bytes[..prefix_len],
            receipt_stamp.identity(),
            Some((length, digest)),
            memory,
        )
        .map_err(evidence)?
    } else {
        origin
    };
    let mut work = MemoryBox::new(
        TerminalWork {
            ready,
            scope,
            parent,
            origin: full_origin,
            receipt_name: name,
            source_name,
            source_name_len,
            receipt_only,
            root_metadata_receipt,
            receipt_stamp,
            receipt_nonce,
            receipt_length: n as u64,
            append_offset: n as u64,
            prefix_length: prefix_len,
            prefix_digest: Sha256::digest(&bytes[..prefix_len]).into(),
            payload_stamp: stamp,
            payload_digest: digest,
            payload_length: length,
            stage: 0,
            frame: [0; 512],
            held_payload: held,
        },
        memory,
    )
    .map_err(|_| CandidateError::ResourceLimit)?;
    let tail = &bytes[prefix_len..n];
    if tail.len() > 1536 {
        report.unknown = true;
        return Ok(None);
    }
    for (i, frame) in tail.chunks_exact(512).enumerate() {
        let frame: &[u8; 512] = frame.try_into().unwrap();
        if !workspace_frame_valid(frame, &work, (i + 1) as u8)
            || u64::from_le_bytes(frame[16..24].try_into().unwrap()) != work.ready.source_epoch()
            || u64::from_le_bytes(frame[24..32].try_into().unwrap()) != work.ready.admission_epoch()
        {
            report.unknown = true;
            return Ok(None);
        }
        if i == 0 {
            let journal_length = u64::from_le_bytes(frame[152..160].try_into().unwrap());
            let journal_digest: [u8; 32] = frame[160..192].try_into().unwrap();
            if work.held_payload.is_some() && (length != journal_length || digest != journal_digest)
            {
                return Ok(None);
            }
            work.payload_length = journal_length;
            work.payload_digest = journal_digest;
        }
        if work.held_payload.is_none() && frame[72..152].iter().any(|x| *x != 0) {
            let stamp = FixedFileStamp::decode_checkpoint(frame[72..152].try_into().unwrap())
                .map_err(admission)?;
            if stamp.identity() != work.origin.binding.output {
                return Ok(None);
            }
            work.payload_stamp = Some(stamp);
        }
        if i > 0
            && (frame[152..160] != work.payload_length.to_le_bytes()
                || frame[160..192] != work.payload_digest)
        {
            return Ok(None);
        }
        work.stage = (i + 1) as u8;
    }
    if work.stage == 0 && work.held_payload.is_none() && !work.receipt_only {
        if !work.origin.directory && !work.origin.fifo {
            // A producer may already have consumed its temporary file. The
            // genuine nonce-bound receipt remains our metadata; no payload is
            // adopted or removed by this receipt-only transition.
            work.receipt_only = true;
        } else {
            report.unknown = true;
            return Ok(None);
        }
    }
    if work.receipt_only {
        if !tail.is_empty() {
            report.unknown = true;
            return Ok(None);
        }
        work.stage = 4;
    }
    work.frame = workspace_retire_frame(
        &work,
        work.stage + 1,
        work.ready.source_epoch(),
        work.ready.admission_epoch(),
    );
    let partial = &tail[(tail.len() / 512) * 512..];
    if partial != &work.frame[..partial.len()] {
        report.unknown = true;
        return Ok(None);
    }
    work.append_offset = (prefix_len + (tail.len() / 512) * 512) as u64;
    report.pending = true;
    report.reasons |= 1 << 7;

    Ok(Some(work))
}
fn workspace_tombstone(operation: [u8; 32]) -> [u8; 73] {
    let mut name = [0; 73];
    name[..9].copy_from_slice(b".retired-");
    name[9..].copy_from_slice(&encode_key(&operation));
    name
}
impl TerminalWork {
    fn advance(
        &mut self,
        grant: &mut MutationGrant,
        report: &mut CandidateReport,
    ) -> Result<(), locks::FixedControlError> {
        let stage = self.stage;
        let scope = self.scope;
        let origin = self.origin;
        let source_name = self.source_name;
        let source_name_len = self.source_name_len;
        let receipt_only = self.receipt_only;
        let root_metadata_receipt = self.root_metadata_receipt;
        let name = self.receipt_name;
        let payload_length = self.payload_length;
        let receipt_stamp = self.receipt_stamp;
        let receipt_nonce = self.receipt_nonce;
        let receipt_length = self.receipt_length;
        let append_offset = self.append_offset;
        let payload_stamp = self.payload_stamp;
        let frame = self.frame;
        let parent = &self.parent;
        let effects = parent.depth + 25;
        crate::storage::maintenance::lifecycle::controls::with_terminal_workspace(
            &mut self.ready,
            grant,
            effects,
            &mut |lease, grant| {
                let invalid =
                    || locks::FixedControlError::Invalid(locks::FixedControlProblem::Changed);
                if lease.origin_scope() != scope {
                    return Err(invalid());
                }
                let root = lease.directory();
                let registry = root.open_directory(b".workspace-origins")?;
                if registry.identity() != scope.registry {
                    return Err(invalid());
                }
                let mut receipt = registry.open_existing(&name)?;
                receipt_stamp.recheck(&receipt)?;
                if receipt.metadata()?.len() != receipt_length
                    || locks::created_file_nonce(&receipt)? != Some(receipt_nonce)
                {
                    return Err(invalid());
                }
                let parent_dir = workspace_parent(root, parent)?;
                let parent = parent_dir.as_ref().unwrap_or(root);
                let source = &source_name[..source_name_len as usize];
                let private = workspace_tombstone(origin.binding.operation);
                let append = |receipt: &mut std::fs::File,
                              grant: &mut MutationGrant|
                 -> Result<(), locks::FixedControlError> {
                    use std::io::{Seek, SeekFrom, Write};
                    grant.check_time()?;
                    receipt.seek(SeekFrom::Start(append_offset))?;
                    receipt.write_all(&frame)?;
                    receipt.sync_all()?;
                    let mut actual = [0; 512];
                    locks::read_fixed_range(receipt, append_offset, &mut actual)?;
                    if actual != frame {
                        return Err(invalid());
                    }
                    Ok(())
                };
                if receipt_only {
                    // Terminal admission rechecks the root metadata seal. Its
                    // creator receipt can be disposed while the exact sealed
                    // root control stays for the fixed-name final removal.
                    if !root_metadata_receipt {
                        let present = if origin.control {
                            workspace_control_present(parent, &origin)?
                        } else {
                            workspace_file_matches(
                                parent,
                                source,
                                origin.binding.output,
                                origin.binding.operation,
                            )? || workspace_file_matches(
                                root,
                                &private,
                                origin.binding.output,
                                origin.binding.operation,
                            )?
                        };
                        if present {
                            return Err(invalid());
                        }
                    }
                    grant.check_time()?;
                    registry.unlink_file(&name, origin.receipt)?;
                    registry.sync_namespace()?;
                    report.mutated_entries += 1;
                    report.reclaimed_entries += 1;
                    report.reclaimed_bytes = report.reclaimed_bytes.saturating_add(receipt_length);
                    return Ok(());
                }
                if origin.fifo {
                    #[cfg(unix)]
                    {
                        let pin =
                            crate::storage::maintenance::lifecycle::controls::workspace_fifo_pin_name(&origin.binding);
                        match stage {
                            0 => {
                                append(&mut receipt, grant)?;
                            }
                            1 => {
                                // A public replacement is retained. Only the actual
                                // creator identity can consume the public FIFO link.
                                match parent.open_pinned_fifo(source, origin.binding.output, 2) {
                                    Ok(_held) => {
                                        let _pin = registry.open_pinned_fifo(
                                            &pin,
                                            origin.binding.output,
                                            2,
                                        )?;
                                        grant.check_time()?;
                                        parent.unlink_pinned_fifo(
                                            source,
                                            origin.binding.output,
                                            2,
                                        )?;
                                        parent.sync_namespace()?;
                                        report.mutated_entries += 1;
                                        report.reclaimed_entries += 1;
                                    }
                                    Err(_) => {
                                        let _pin = registry.open_pinned_fifo(
                                            &pin,
                                            origin.binding.output,
                                            1,
                                        )?;
                                    }
                                }
                                append(&mut receipt, grant)?;
                            }
                            2 => {
                                match registry.open_pinned_fifo(&pin, origin.binding.output, 1) {
                                    Ok(_held) => {
                                        grant.check_time()?;
                                        registry.unlink_pinned_fifo(
                                            &pin,
                                            origin.binding.output,
                                            1,
                                        )?;
                                        registry.sync_namespace()?;
                                        report.mutated_entries += 1;
                                        report.reclaimed_entries += 1;
                                    }
                                    Err(error) if absent(&error) => {}
                                    Err(error) => return Err(error.into()),
                                }
                                append(&mut receipt, grant)?;
                            }
                            3 => {
                                match registry.open_pinned_fifo(&pin, origin.binding.output, 1) {
                                    Err(error) if absent(&error) => {}
                                    _ => return Err(invalid()),
                                }
                                grant.check_time()?;
                                registry.unlink_file(&name, origin.receipt)?;
                                registry.sync_namespace()?;
                                report.mutated_entries += 1;
                                report.reclaimed_entries += 1;
                                report.reclaimed_bytes =
                                    report.reclaimed_bytes.saturating_add(receipt_length);
                            }
                            _ => return Err(invalid()),
                        }
                        return Ok(());
                    }
                    #[cfg(not(unix))]
                    {
                        return Err(invalid());
                    }
                }
                if origin.directory {
                    match stage {
                        0 => append(&mut receipt, grant)?,
                        1 => {
                            match parent.open_directory(source) {
                                Ok(directory) => {
                                    if directory.identity() != origin.binding.output {
                                        return Err(invalid());
                                    }
                                    let file = directory.pin_handle()?;
                                    payload_stamp.ok_or_else(invalid)?.recheck(&file)?;
                                    if locks::created_file_nonce(&file)?
                                        != Some(origin.binding.operation)
                                    {
                                        return Err(invalid());
                                    }
                                    grant.check_time()?;
                                    // Atomic emptiness is checked by the OS;
                                    // unknown concurrent children stay public.
                                    parent.remove_empty_directory(source, origin.binding.output)?;
                                    parent.sync_namespace()?;
                                    report.mutated_entries += 1;
                                    report.reclaimed_entries += 1;
                                }
                                Err(e) if absent(&e) => {}
                                Err(e) => return Err(e.into()),
                            }
                            append(&mut receipt, grant)?;
                        }
                        2 => {
                            match parent.open_directory_readonly(source) {
                                Err(e) if absent(&e) => {}
                                _ => return Err(invalid()),
                            }
                            append(&mut receipt, grant)?;
                        }
                        3 => {
                            match parent.open_directory_readonly(source) {
                                Err(e) if absent(&e) => {}
                                _ => return Err(invalid()),
                            }
                            grant.check_time()?;
                            registry.unlink_file(&name, origin.receipt)?;
                            registry.sync_namespace()?;
                            report.mutated_entries += 1;
                            report.reclaimed_entries += 1;
                            report.reclaimed_bytes =
                                report.reclaimed_bytes.saturating_add(receipt_length);
                        }
                        _ => return Err(invalid()),
                    }
                    return Ok(());
                }
                match stage {
                    0 => append(&mut receipt, grant)?,
                    1 => {
                        match root.open_existing(&private) {
                            Ok(file) => {
                                if Some(FixedFileStamp::capture(&file, FixedControlKind::File)?)
                                    != payload_stamp
                                    || locks::created_file_nonce(&file)?
                                        != Some(origin.binding.operation)
                                {
                                    return Err(invalid());
                                }
                            }
                            Err(e) if absent(&e) => {
                                let file = parent.open_existing(source)?;
                                payload_stamp.ok_or_else(invalid)?.recheck(&file)?;
                                if locks::created_file_nonce(&file)?
                                    != Some(origin.binding.operation)
                                {
                                    return Err(invalid());
                                }
                                grant.check_time()?;
                                parent.rename_file_no_replace(
                                    source,
                                    root,
                                    &private,
                                    origin.binding.output,
                                )?;
                                parent.sync_namespace()?;
                                root.sync_namespace()?;
                                let moved = root.open_readonly_file(&private)?;
                                let actual =
                                    FixedFileStamp::capture(&moved, FixedControlKind::File)?;
                                let mut before = [0; 80];
                                let mut after = [0; 80];
                                payload_stamp
                                    .ok_or_else(invalid)?
                                    .encode_checkpoint(&mut before);
                                actual.encode_checkpoint(&mut after);
                                if before[..64] != after[..64]
                                    || locks::created_file_nonce(&moved)?
                                        != Some(origin.binding.operation)
                                {
                                    return Err(invalid());
                                }
                                report.mutated_entries += 1;
                                // Preparation must observe the actual post-own
                                // stamp outside authority before sealing Detached.
                                return Ok(());
                            }
                            Err(e) => return Err(e.into()),
                        }
                        append(&mut receipt, grant)?;
                    }
                    2 => {
                        match root.open_existing(&private) {
                            Ok(file) => {
                                payload_stamp.ok_or_else(invalid)?.recheck(&file)?;
                                if locks::created_file_nonce(&file)?
                                    != Some(origin.binding.operation)
                                {
                                    return Err(invalid());
                                }
                                grant.check_time()?;
                                root.unlink_file(&private, origin.binding.output)?;
                                root.sync_namespace()?;
                                report.mutated_entries += 1;
                                report.reclaimed_entries += 1;
                                report.reclaimed_bytes =
                                    report.reclaimed_bytes.saturating_add(payload_length);
                            }
                            Err(e) if absent(&e) => {}
                            Err(e) => return Err(e.into()),
                        }
                        append(&mut receipt, grant)?;
                    }
                    3 => {
                        if workspace_file_matches(
                            root,
                            &private,
                            origin.binding.output,
                            origin.binding.operation,
                        )? || workspace_file_matches(
                            parent,
                            source,
                            origin.binding.output,
                            origin.binding.operation,
                        )? {
                            return Err(invalid());
                        }
                        grant.check_time()?;
                        registry.unlink_file(&name, origin.receipt)?;
                        registry.sync_namespace()?;
                        report.mutated_entries += 1;
                        report.reclaimed_entries += 1;
                        report.reclaimed_bytes =
                            report.reclaimed_bytes.saturating_add(receipt_length);
                    }
                    _ => return Err(invalid()),
                }
                Ok(())
            },
        )
        .map(|_| ())
    }
}

/// Membership in a durably completed rooted R4 cohort. Fields stay private to
/// the actual stream publisher/selector; decoding an association or certificate
/// independently cannot construct this token.
pub(crate) use crate::storage::maintenance::legacy::engine::LegacyStagingCohortLeaf;

fn workspace_file_matches(
    parent: &RootedDirectory,
    name: &[u8],
    id: locks::FileIdentity,
    nonce: [u8; 32],
) -> std::io::Result<bool> {
    match parent.open_readonly_file(name) {
        Ok(file) => Ok(locks::file_identity(&file).map_err(|error| match error {
            crate::error::NativeError::Io(error) => error,
            _ => std::io::Error::from(std::io::ErrorKind::InvalidData),
        })? == id
            && locks::created_file_nonce(&file)? == Some(nonce)),
        Err(e) if absent(&e) => Ok(false),
        Err(e) => Err(e),
    }
}
fn workspace_control_present(
    parent: &RootedDirectory,
    origin: &crate::storage::maintenance::lifecycle::origin::WorkspaceOriginFacts,
) -> std::io::Result<bool> {
    Ok(workspace_file_matches(
        parent,
        &origin.binding.name[..origin.binding.name_len as usize],
        origin.binding.output,
        origin.binding.operation,
    )? || workspace_file_matches(
        parent,
        &origin.intended_name[..origin.intended_name_len as usize],
        origin.binding.output,
        origin.binding.operation,
    )?)
}

fn workspace_registered_metadata(
    origin: &crate::storage::maintenance::lifecycle::origin::WorkspaceOriginFacts,
    ready: &crate::storage::maintenance::lifecycle::controls::PreparedTerminalWorkspace,
) -> bool {
    origin.control
        && origin.binding.parent == origin.binding.root
        && ready.metadata_proofs().iter().flatten().any(|proof| {
            proof.identity == origin.binding.output
                && proof.operation == origin.binding.operation
                && proof.receipt == Some(origin.receipt)
        })
}
