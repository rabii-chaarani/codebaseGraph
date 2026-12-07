//! Replacement-backup recovery facts and single-leaf effects. Journal ownership
//! and durable intent belong to the candidate engine, never to this adapter.
use crate::storage::maintenance::legacy::association::LegacyAssociation;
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
mod preparation;
mod recovery;
mod source;

pub(crate) use address::BackupAddress;
pub(crate) use preparation::prepare_work;
pub(crate) use recovery::control::is_backup_payload;
#[cfg(test)]
use recovery::prefix::retained_prefix_len;
use recovery::{
    control::{boxed_restore_control, control_work},
    marker::{creator, marker_wire, only_origin, MARKER},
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
impl From<io::Error> for BackupIssue {
    fn from(error: io::Error) -> Self {
        Self::Io(error.kind())
    }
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
fn changed() -> FixedControlError {
    FixedControlError::Invalid(FixedControlProblem::Changed)
}
fn fixed_issue(e: BackupIssue) -> FixedControlError {
    match e {
        BackupIssue::ResourceLimit => FixedControlError::Resource(
            crate::storage::maintenance::collection::budget::ResourceLimit::CeilingExceeded,
        ),
        BackupIssue::Io(kind) => std::io::Error::from(kind).into(),
        _ => changed(),
    }
}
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
impl BackupPreparationState {
    pub(crate) fn has_parked_payloads(&self) -> bool {
        self.certified.is_some() || self.selected.job.is_some() || self.selected.transport.is_some()
    }
    pub(crate) fn clear(&mut self) {
        self.certified = None;
        self.created = None;
        self.selected.clear();
        self.address = None;
    }
    pub(crate) fn accept_certified(
        &mut self,
        backup: PreparedBackup,
        memory: &CleanupMemory,
    ) -> Result<(), BackupIssue> {
        self.certified =
            Some(MemoryBox::new(backup, memory).map_err(|_| BackupIssue::ResourceLimit)?);
        Ok(())
    }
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
    Create {
        ready: MemoryBox<PreparedCanonical>,
        metadata: MemoryBox<PreparedPrivateMetadata>,
        control: MemoryBox<RestoreControl>,
        marker_wire: [u8; 512],
        created: Option<CreatedDestination>,
    },
    Restore {
        ready: MemoryBox<PreparedCanonical>,
        metadata: MemoryBox<PreparedPrivateMetadata>,
        control: MemoryBox<RestoreControl>,
        database: File,
        manifest: File,
        source: RootedDirectory,
        payload: File,
        marker_wire: [u8; 512],
    },
    CleanupSource {
        ready: MemoryBox<PreparedCanonical>,
        metadata: MemoryBox<PreparedPrivateMetadata>,
        control: MemoryBox<RestoreControl>,
        restored: FixedFileStamp,
        source: RootedDirectory,
        receipt: Option<File>,
        scratch: MemoryBox<[u8; 4096]>,
    },
}
pub(crate) struct BackupWork {
    action: BackupAction,
    unknown: bool,
}
#[inline(never)]
// Restore stages carry separate canonical/metadata capabilities and cooperative resource controls.
#[allow(clippy::too_many_arguments)]
fn prepare_restore(
    target: &MaintenanceTarget,
    domain: &ReferenceDomain,
    expected: &ReferenceEpoch,
    state: &mut BackupPreparationState,
    ready: MemoryBox<PreparedCanonical>,
    metadata: MemoryBox<PreparedPrivateMetadata>,
    memory: &CleanupMemory,
    cancel: &dyn Fn() -> bool,
) -> Result<Option<MemoryBox<BackupWork>>, FixedControlError> {
    let payload = metadata.payload().ok_or_else(changed)?;

    let control = boxed_restore_control(payload, memory)?;
    if control.record.root != ready.origin_scope().root || control.association == [0; 32] {
        return Err(changed());
    }
    verify_backup_prefix(&metadata, &control, memory, cancel)?;
    let address =
        BackupAddress::parse(&control.record.name[..usize::from(control.record.name_len)])
            .ok_or_else(changed)?;
    let canonical = address.canonical();
    let root = RootedDirectory::open_readonly_root(domain.artifact_root(), control.record.root)?;
    let shard = root.open_directory_readonly(&canonical[..2])?;
    if shard.identity() != control.record.shard {
        return Err(changed());
    }
    let (database, manifest) = open_current_source(target, memory).map_err(fixed_issue)?;
    control.database.recheck(&database)?;
    control.manifest.recheck(&manifest)?;
    if control.record.stage == 4 {
        let destination = shard.open_directory_readonly(&canonical)?;
        if destination.identity() != control.record.destination {
            return Err(changed());
        }
        creator(&destination, control.record, &marker_wire(control.record))?;
        let restored = destination.open_readonly_file(b"partition.json")?;
        if crate::storage::locks::file_identity(&restored).map_err(|_| changed())?
            != control.record.payload.identity()
        {
            return Err(changed());
        }
        verify_digest(
            &restored,
            control.record.payload.len(),
            control.record.digest,
            cancel,
        )?;
    }
    let source = match shard.open_directory_readonly(address.name()) {
        Ok(source) => source,
        Err(error)
            if error.kind() == io::ErrorKind::NotFound
                && control.record.stage == 4
                && control.source_receipt.is_some() =>
        {
            return control_work(metadata, &control.cursor, memory, cancel).map(Some);
        }
        Err(error) => return Err(error.into()),
    };
    if source.identity() != control.record.source {
        return Err(changed());
    }
    if control.record.stage == 4 {
        return prepare_cleanup(
            ready, metadata, control, shard, source, database, manifest, canonical, expected,
            memory, cancel,
        );
    }
    if control.record.stage == 1 {
        return prepare_creation(
            ready, metadata, control, shard, source, canonical, expected, state, memory, cancel,
        );
    }
    let destination = shard.open_directory_readonly(&canonical)?;
    if destination.identity() != control.record.destination {
        return Err(changed());
    }
    creator(&destination, control.record, &marker_wire(control.record))?;
    if control.record.stage == 3 {
        return prepare_verified(
            metadata,
            control,
            root,
            source,
            address,
            destination,
            expected,
            memory,
            cancel,
        );
    }
    prepare_move(
        ready,
        metadata,
        control,
        source,
        database,
        manifest,
        destination,
        expected,
        memory,
        cancel,
    )
}
#[inline(never)]
// Cleanup retains distinct rooted handles, payload files and sealed control without changing layout.
#[allow(clippy::too_many_arguments)]
fn prepare_cleanup(
    ready: MemoryBox<PreparedCanonical>,
    metadata: MemoryBox<PreparedPrivateMetadata>,
    mut control: MemoryBox<RestoreControl>,
    shard: RootedDirectory,
    source: RootedDirectory,
    database: File,
    manifest: File,
    canonical: [u8; 64],
    expected: &ReferenceEpoch,
    memory: &CleanupMemory,
    cancel: &dyn Fn() -> bool,
) -> Result<Option<MemoryBox<BackupWork>>, FixedControlError> {
    let Some(receipt_stamp) = control.source_receipt else {
        let mut work = control_work(metadata, &control.cursor, memory, cancel)?;
        work.unknown = true;
        return Ok(Some(work));
    };
    let mut scratch = [0; 4096];
    if !only_origin(&source, &mut scratch)? {
        let mut work = control_work(metadata, &control.cursor, memory, cancel)?;
        work.unknown = true;
        return Ok(Some(work));
    }
    let receipt = match source
        .open_readonly_file(crate::storage::maintenance::lifecycle::origin::ORIGIN_NAME)
    {
        Ok(receipt) => {
            receipt_stamp.recheck(&receipt)?;
            Some(receipt)
        }
        Err(error) if error.kind() == io::ErrorKind::NotFound => None,
        Err(error) => return Err(error.into()),
    };
    let destination = shard.open_directory_readonly(&canonical)?;
    if destination.identity() != control.record.destination {
        return Err(changed());
    }
    creator(&destination, control.record, &marker_wire(control.record))?;
    drop((database, manifest));
    let restored = destination.open_readonly_file(b"partition.json")?;
    if crate::storage::locks::file_identity(&restored).map_err(|_| changed())?
        != control.record.payload.identity()
    {
        return Err(changed());
    }
    verify_digest(
        &restored,
        control.record.payload.len(),
        control.record.digest,
        cancel,
    )?;
    let restored = FixedFileStamp::capture(&restored, FixedControlKind::File)?;
    control.epoch = expected.counter();
    MemoryBox::new(
        BackupWork {
            unknown: false,
            action: BackupAction::CleanupSource {
                ready,
                metadata,
                control,
                restored,
                source,
                receipt,
                scratch: MemoryBox::new(scratch, memory).map_err(FixedControlError::Resource)?,
            },
        },
        memory,
    )
    .map(Some)
    .map_err(FixedControlError::Resource)
}
#[inline(never)]
// Creation keeps actual source/shard handles separate from mutable restore control and budget.
#[allow(clippy::too_many_arguments)]
fn prepare_creation(
    ready: MemoryBox<PreparedCanonical>,
    metadata: MemoryBox<PreparedPrivateMetadata>,
    mut control: MemoryBox<RestoreControl>,
    shard: RootedDirectory,
    source: RootedDirectory,
    canonical: [u8; 64],
    expected: &ReferenceEpoch,
    state: &mut BackupPreparationState,
    memory: &CleanupMemory,
    cancel: &dyn Fn() -> bool,
) -> Result<Option<MemoryBox<BackupWork>>, FixedControlError> {
    if let Some(created) = state.created.take() {
        let directory = shard.open_directory_readonly(&canonical)?;
        if directory.identity() != created.directory
            || creator(&directory, control.record, &marker_wire(control.record))? != created.marker
            || created.epoch != expected.counter()
        {
            return Err(changed());
        }
        control.record.stage = 2;
        control.record.destination = created.directory;
        control.epoch = created.epoch;
        return control_work(metadata, &control.encode(), memory, cancel).map(Some);
    }
    match shard.open_directory_readonly(&canonical) {
        Ok(directory) => {
            let _marker = creator(&directory, control.record, &marker_wire(control.record))?;
            control.record.stage = 2;
            control.record.destination = directory.identity();
            control.epoch = expected.counter();
            return control_work(metadata, &control.encode(), memory, cancel).map(Some);
        }
        Err(error) if error.kind() == io::ErrorKind::NotFound => {}
        Err(error) => return Err(error.into()),
    }
    if expected.counter() != control.epoch {
        return Err(changed());
    }
    control
        .record
        .payload
        .recheck(&source.open_readonly_file(b"partition.json")?)?;
    let marker_wire = marker_wire(control.record);
    MemoryBox::new(
        BackupWork {
            unknown: false,
            action: BackupAction::Create {
                ready,
                metadata,
                control,
                marker_wire,
                created: None,
            },
        },
        memory,
    )
    .map(Some)
    .map_err(FixedControlError::Resource)
}
#[inline(never)]
// Destination verification retains separate rooted capabilities, source epoch and bounded resources.
#[allow(clippy::too_many_arguments)]
fn prepare_verified(
    metadata: MemoryBox<PreparedPrivateMetadata>,
    mut control: MemoryBox<RestoreControl>,
    root: RootedDirectory,
    source: RootedDirectory,
    address: BackupAddress,
    destination: RootedDirectory,
    expected: &ReferenceEpoch,
    memory: &CleanupMemory,
    cancel: &dyn Fn() -> bool,
) -> Result<Option<MemoryBox<BackupWork>>, FixedControlError> {
    // An actual destination observation, rather than a stored usable claim,
    // confirms the exact old payload survived its no-replace move.
    let payload = destination.open_readonly_file(b"partition.json")?;
    if crate::storage::locks::file_identity(&payload).map_err(|_| changed())?
        != control.record.payload.identity()
    {
        return Err(changed());
    }
    verify_digest(
        &payload,
        control.record.payload.len(),
        control.record.digest,
        cancel,
    )?;
    let origin = crate::storage::maintenance::lifecycle::origin::observe_detached_artifact_origin(
        &root,
        &source,
        &payload,
        address.key(),
        memory,
        cancel,
    );
    let mut scratch = [0; 4096];
    if let Ok(crate::storage::maintenance::lifecycle::origin::OriginObservation::Observed(facts)) =
        origin
    {
        if facts.directory_created
            && facts.directory == source.identity()
            && facts.payload == control.record.payload.identity()
            && facts.byte_len == control.record.payload.len()
            && facts.payload_sha256 == control.record.digest
            && only_origin(&source, &mut scratch)?
        {
            let receipt = source
                .open_readonly_file(crate::storage::maintenance::lifecycle::origin::ORIGIN_NAME)?;
            let stamp = FixedFileStamp::capture(&receipt, FixedControlKind::File)?;
            if stamp.identity() == facts.receipt {
                control.source_receipt = Some(stamp);
            }
        }
    }
    control.record.stage = 4;
    control.epoch = expected.counter();
    control_work(metadata, &control.encode(), memory, cancel).map(Some)
}
#[inline(never)]
// No-replace transport keeps source/destination handles explicit alongside control and epoch.
#[allow(clippy::too_many_arguments)]
fn prepare_move(
    ready: MemoryBox<PreparedCanonical>,
    metadata: MemoryBox<PreparedPrivateMetadata>,
    mut control: MemoryBox<RestoreControl>,
    source: RootedDirectory,
    database: File,
    manifest: File,
    destination: RootedDirectory,
    expected: &ReferenceEpoch,
    memory: &CleanupMemory,
    cancel: &dyn Fn() -> bool,
) -> Result<Option<MemoryBox<BackupWork>>, FixedControlError> {
    if control.record.stage != 2 {
        return Err(changed());
    }
    let payload = match source.open_readonly_file(b"partition.json") {
        Ok(payload) => {
            if expected.counter() != control.epoch {
                return Err(changed());
            }
            control.record.payload.recheck(&payload)?;
            verify_digest(
                &payload,
                control.record.payload.len(),
                control.record.digest,
                cancel,
            )?;
            match destination.open_readonly_file(b"partition.json") {
                Err(error) if error.kind() == io::ErrorKind::NotFound => {}
                _ => return Err(changed()),
            }
            payload
        }
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            let payload = destination.open_readonly_file(b"partition.json")?;
            if crate::storage::locks::file_identity(&payload).map_err(|_| changed())?
                != control.record.payload.identity()
            {
                return Err(changed());
            }
            verify_digest(
                &payload,
                control.record.payload.len(),
                control.record.digest,
                cancel,
            )?;
            control.record.stage = 3;
            control.epoch = expected.counter();
            return control_work(metadata, &control.encode(), memory, cancel).map(Some);
        }
        Err(error) => return Err(error.into()),
    };
    MemoryBox::new(
        BackupWork {
            unknown: false,
            action: BackupAction::Restore {
                ready,
                metadata,
                marker_wire: marker_wire(control.record),
                control,
                database,
                manifest,
                source,
                payload,
            },
        },
        memory,
    )
    .map(Some)
    .map_err(FixedControlError::Resource)
}
fn verify_digest(
    file: &File,
    len: u64,
    expected: [u8; 32],
    cancel: &dyn Fn() -> bool,
) -> Result<(), FixedControlError> {
    let before = FixedFileStamp::capture(file, FixedControlKind::File)?;
    if before.len() != len {
        return Err(changed());
    }
    let mut bytes = [0; 4096];
    let mut offset = 0;
    let mut digest = Sha256::new();
    while offset < len {
        if cancel() {
            return Err(changed());
        }
        let n = usize::try_from((len - offset).min(bytes.len() as u64)).map_err(|_| changed())?;
        crate::storage::locks::read_fixed_range(file, offset, &mut bytes[..n])?;
        digest.update(&bytes[..n]);
        offset += n as u64;
    }
    before.recheck(file)?;
    if digest.finalize()[..] != expected {
        return Err(changed());
    }
    Ok(())
}
impl BackupWork {
    pub(crate) fn advance(
        &mut self,
        grant: &mut MutationGrant,
        _confirmation: Option<
            &crate::storage::maintenance::collection::scheduler::LegacyQuiescenceConfirmation<'_>,
        >,
    ) -> Result<CandidateReport, FixedControlError> {
        let mut report = CandidateReport {
            pending: true,
            unknown: self.unknown,
            reasons: u64::from(self.unknown),
            checked_categories: 1 << 1,
            inspected_entries: 1,
            ..Default::default()
        };
        match &mut self.action {
            BackupAction::PreparationPending => {}
            BackupAction::Association { step, committed } => {
                **committed = Some(step.advance(grant)?);
            }
            BackupAction::Control {
                metadata,
                update,
                reset_stream,
            } => {
                admission::with_private_metadata(
                    metadata,
                    grant,
                    update.effects() + usize::from(reset_stream.is_some()) * 2,
                    &mut |mutation, grant| {
                        if let Some(len) = reset_stream {
                            mutation.reset_stream(*len, grant)?;
                        }
                        mutation.publish_control(update, grant)
                    },
                )?;
            }
            BackupAction::Create {
                ready,
                metadata,
                control,
                marker_wire,
                created,
            } => {
                let address = BackupAddress::parse(
                    &control.record.name[..usize::from(control.record.name_len)],
                )
                .ok_or_else(changed)?;
                let canonical = address.canonical();
                let mut observed = None;
                admission::with_prepared_canonical(ready, grant, 30, &mut |mutation, grant| {
                    if mutation.directory().identity() != control.record.root
                        || mutation.epoch().before != control.epoch
                    {
                        return Err(changed());
                    }
                    admission::with_reserved_canonical_private_metadata(
                        metadata,
                        mutation,
                        grant,
                        0,
                        &mut |_, _| Ok(()),
                    )?;
                    let shard = mutation
                        .directory()
                        .open_directory_readonly(&canonical[..2])?;
                    if shard.identity() != control.record.shard {
                        return Err(changed());
                    }
                    let source = shard.open_directory_readonly(address.name())?;
                    if source.identity() != control.record.source {
                        return Err(changed());
                    }
                    control
                        .record
                        .payload
                        .recheck(&source.open_readonly_file(b"partition.json")?)?;
                    grant.check_time()?;
                    let directory = shard.create_directory(&canonical)?;
                    crate::storage::locks::set_created_file_nonce(
                        &directory.pin_handle()?,
                        &control.record.operation,
                    )?;
                    let marker = directory.create_new(MARKER)?;
                    crate::storage::locks::set_created_file_nonce(
                        &marker,
                        &control.record.operation,
                    )?;
                    crate::storage::locks::write_fixed_range(&marker, 0, marker_wire, grant)?;
                    directory.sync_namespace()?;
                    shard.sync_namespace()?;
                    let stamp = creator(&directory, control.record, marker_wire)?;
                    #[cfg(all(test, debug_assertions))]
                    fault::cut(control.record.root, BackupFault::AfterCreatorSync);
                    observed = Some(CreatedDestination {
                        directory: directory.identity(),
                        epoch: mutation.epoch().after,
                        marker: stamp,
                    });
                    Ok(())
                })?;
                *created = observed;
                report.mutated_entries = 1;
            }
            BackupAction::CleanupSource {
                ready,
                metadata,
                control,
                restored,
                source,
                receipt,
                scratch,
            } => {
                let address = BackupAddress::parse(
                    &control.record.name[..usize::from(control.record.name_len)],
                )
                .ok_or_else(changed)?;
                let canonical = address.canonical();
                admission::with_prepared_canonical(ready, grant, 30, &mut |mutation, grant| {
                    if mutation.directory().identity() != control.record.root
                        || mutation.epoch().before != control.epoch
                    {
                        return Err(changed());
                    }
                    admission::with_reserved_canonical_private_metadata(
                        metadata,
                        mutation,
                        grant,
                        0,
                        &mut |_, _| Ok(()),
                    )?;
                    let shard = mutation
                        .directory()
                        .open_directory_readonly(&canonical[..2])?;
                    if shard.identity() != control.record.shard
                        || shard.open_directory_readonly(address.name())?.identity()
                            != control.record.source
                    {
                        return Err(changed());
                    }
                    let destination = shard.open_directory_readonly(&canonical)?;
                    if destination.identity() != control.record.destination
                        || source.identity() != control.record.source
                    {
                        return Err(changed());
                    }
                    restored.recheck(&destination.open_readonly_file(b"partition.json")?)?;
                    if !source.contains_only(
                        Some(crate::storage::maintenance::lifecycle::origin::ORIGIN_NAME),
                        scratch,
                        grant,
                    )? {
                        return Err(changed());
                    }
                    let expected = control.source_receipt.ok_or_else(changed)?;
                    if let Some(file) = receipt {
                        expected.recheck(file)?;
                        expected.recheck(&source.open_readonly_file(
                            crate::storage::maintenance::lifecycle::origin::ORIGIN_NAME,
                        )?)?;
                        grant.check_time()?;
                        source.unlink_file(
                            crate::storage::maintenance::lifecycle::origin::ORIGIN_NAME,
                            expected.identity(),
                        )?;
                        source.sync_namespace()?;
                    } else {
                        match source.open_readonly_file(
                            crate::storage::maintenance::lifecycle::origin::ORIGIN_NAME,
                        ) {
                            Err(error) if error.kind() == io::ErrorKind::NotFound => {}
                            _ => return Err(changed()),
                        }
                    }
                    grant.check_time()?;
                    shard.remove_empty_directory(address.name(), control.record.source)?;
                    shard.sync_namespace()?;
                    Ok(())
                })?;
                report.mutated_entries = 1;
                report.reclaimed_entries = 1;
            }
            BackupAction::Restore {
                ready,
                metadata,
                control,
                database,
                manifest,
                source,
                payload,
                marker_wire,
            } => {
                let address = BackupAddress::parse(
                    &control.record.name[..usize::from(control.record.name_len)],
                )
                .ok_or_else(changed)?;
                let canonical = address.canonical();
                admission::with_prepared_canonical(ready, grant, 32, &mut |mutation, grant| {
                    if mutation.directory().identity() != control.record.root
                        || mutation.epoch().before != control.epoch
                    {
                        return Err(changed());
                    }
                    admission::with_reserved_canonical_private_metadata(
                        metadata,
                        mutation,
                        grant,
                        0,
                        &mut |_, _| Ok(()),
                    )?;
                    control.database.recheck(database)?;
                    control.manifest.recheck(manifest)?;
                    let shard = mutation
                        .directory()
                        .open_directory_readonly(&canonical[..2])?;
                    if shard.identity() != control.record.shard
                        || shard.open_directory_readonly(address.name())?.identity()
                            != control.record.source
                        || source.identity() != control.record.source
                    {
                        return Err(changed());
                    }
                    let destination = shard.open_directory_readonly(&canonical)?;
                    if destination.identity() != control.record.destination {
                        return Err(changed());
                    }
                    creator(&destination, control.record, marker_wire)?;
                    control.record.payload.recheck(payload)?;
                    control
                        .record
                        .payload
                        .recheck(&source.open_readonly_file(b"partition.json")?)?;
                    grant.check_time()?;
                    source.rename_file_no_replace(
                        b"partition.json",
                        &destination,
                        b"partition.json",
                        control.record.payload.identity(),
                    )?;
                    let restored = destination.open_readonly_file(b"partition.json")?;
                    if crate::storage::locks::file_identity(&restored).map_err(|_| changed())?
                        != control.record.payload.identity()
                    {
                        return Err(changed());
                    }
                    destination.sync_namespace()?;
                    source.sync_namespace()?;
                    shard.sync_namespace()?;
                    #[cfg(all(test, debug_assertions))]
                    fault::cut(control.record.root, BackupFault::AfterPayloadRestore);
                    Ok(())
                })?;
                report.mutated_entries = 1;
            }
        }
        Ok(report)
    }
}
pub(crate) fn finish_work(
    work: &mut BackupWork,
    state: &mut BackupPreparationState,
) -> Result<(), FixedControlError> {
    if let BackupAction::Association { committed, .. } = &mut work.action {
        if let Some(committed) = committed.take() {
            crate::storage::maintenance::legacy::stream::association::finish_association_source_step(
                &mut state.selected,
                committed,
            )?;
        }
    }
    if let BackupAction::CleanupSource { receipt, .. } = &mut work.action {
        drop(receipt.take());
    }
    if let BackupAction::Create { created, .. } = &mut work.action {
        state.created = created.take();
    }
    Ok(())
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

/// Bounded fair address discovery only. A historical-looking name or a missing
/// destination is never a substitute for selected native/cache association.
pub(crate) fn select_missing_backup(
    root: &RootedDirectory,
    cursor: &crate::storage::maintenance::MaintenanceCursor,
    memory: &CleanupMemory,
    cancel: &dyn Fn() -> bool,
) -> Result<Option<BackupAddress>, BackupIssue> {
    let _floor = memory
        .reserve(16 * 1024)
        .map_err(|_| BackupIssue::ResourceLimit)?;
    let mut selection = cursor.selection();
    let mut root_scratch = [0; 4096];
    let mut shard_scratch = [0; 4096];
    root.visit_entries(&mut root_scratch, &mut |prefix| {
        if cancel() {
            return Err(io::ErrorKind::Interrupted.into());
        }
        if prefix.len() != 2
            || !prefix
                .iter()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(b))
        {
            return Ok(());
        }
        let shard = root.open_directory_readonly(prefix)?;
        shard.visit_entries(&mut shard_scratch, &mut |name| {
            if cancel() {
                return Err(io::ErrorKind::Interrupted.into());
            }
            let Some(address) = BackupAddress::parse(name) else {
                return Ok(());
            };
            let canonical = address.canonical();
            if &canonical[..2] != prefix || address.name().len() > 128 {
                return Ok(());
            }
            match shard.open_directory_readonly(&canonical) {
                Ok(_) => return Ok(()),
                Err(error) if error.kind() == io::ErrorKind::NotFound => {}
                Err(_) => return Ok(()),
            }
            let mut bytes = [0; 128];
            bytes[..address.name().len()].copy_from_slice(address.name());
            selection.observe(
                crate::storage::maintenance::WorkCategory::TemporaryOrBackup,
                crate::storage::maintenance::CursorAddress(bytes),
            );
            Ok(())
        })
    })
    .map_err(|error| {
        if error.kind() == io::ErrorKind::Interrupted {
            BackupIssue::Cancelled
        } else {
            BackupIssue::Io(error.kind())
        }
    })?;
    Ok(selection.selected().and_then(|(_, address)| {
        let len = address.0.iter().position(|byte| *byte == 0).unwrap_or(128);
        BackupAddress::parse(&address.0[..len])
    }))
}

#[cfg(test)]
#[path = "backup/tests/retained_prefix_tests.rs"]
mod retained_prefix_tests;
