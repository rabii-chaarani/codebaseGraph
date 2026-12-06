//! Actual legacy enrollment and scoped mutation. The lower guard module alone
//! supplies noncreating ordinary native/producer use checks.
use super::inventory::{DirectPair, MaintenanceTarget};
use super::locks::{
    self, FileIdentity, FixedControlError, FixedControlKind as Kind,
    FixedControlProblem as Problem, FixedControlScratch, FixedFileStamp, FixedLockedFile, LockMode,
    RootedDirectory,
};
use super::maintenance_admission::PreparedTargetBinding;
use super::maintenance_budget::{CleanupMemory, MemoryReservation, MutationGrant};
use super::maintenance_controls as codec;
use super::maintenance_legacy_guard::*;
use super::maintenance_legacy_guard::{invalid, Binding, Record, STATE};
use super::maintenance_scheduler::LegacyQuiescenceConfirmation;
use std::fs::File;
use std::path::{Path, PathBuf};

mod closed_effect;
mod cohort;
mod cohort_scope;
mod completion;
mod enrollment;
mod entry;
mod publication_recovery;
mod scope_layout;
mod source_birth;
mod source_observation;
mod source_owner;
mod source_preparation;
mod staging_enrollment;
mod staging_scope;

pub(crate) use closed_effect::{with_closed_source, with_closed_staging_source};
pub(crate) use cohort::{observe_accepted_root_cohort_boxed, AcceptedLegacyRootCohort};
use cohort_scope::digest as legacy_cohort_scope;

pub(crate) use completion::{publish::finish_legacy_retirement, with_legacy_root_completion};
use entry::Entry;
use source_birth::PreparedSourceBirth;
use source_observation::{accepted_source_observation, PreparedSourceObservation};
pub(crate) use source_observation::{
    observe_legacy_member_name, observe_legacy_source_version,
    observe_legacy_staging_source_version, LegacyClosedVersion,
};
pub(crate) use source_owner::{reopen_legacy_source_owner, reopen_legacy_staging_owner};
use source_preparation::prepare_legacy_scope_source;
pub(crate) use staging_scope::prepare_legacy_staging_scope_boxed;

pub(crate) enum LegacyScope<'a> {
    DefaultDirect {
        pair: &'a DirectPair,
        artifact_root: &'a Path,
    },
    ManagedGeneration {
        storage_root: &'a Path,
        generation_root: &'a Path,
    },
    ManagedAdministration {
        storage_root: &'a Path,
        generation_root: &'a Path,
    },
}
pub(crate) struct PreparedLegacyScope {
    location: scope_layout::location::Location,
    paths: scope_layout::paths::Paths,
    binding: PreparedTargetBinding,
    coordination: [[u8; locks::COORDINATION_HEADER_BYTES]; 3],
    enrollment_waiting: bool,
    birth: Option<super::maintenance_budget::MemoryBox<PreparedSourceBirth>>,
    observation: Option<super::maintenance_budget::MemoryBox<PreparedSourceObservation>>,
    publication: Option<
        super::maintenance_budget::MemoryBox<
            super::maintenance_legacy_guard::PreparedSourcePublication,
        >,
    >,
    freeze_cache: bool,
    confirmation_source: Option<super::maintenance_admission::LegacyConfirmationSource>,
    captured: scope_layout::captures::Captured,
    _floor: MemoryReservation,
}

pub(crate) fn prepare_legacy_scope(
    target: &MaintenanceTarget,
    binding: &PreparedTargetBinding,
    scope: LegacyScope<'_>,
    freeze_cache: bool,
    memory: &CleanupMemory,
) -> Result<super::maintenance_budget::MemoryBox<PreparedLegacyScope>, FixedControlError> {
    let mut prepared = scope_layout::prepare(target, binding, scope, freeze_cache, memory)?;
    prepare_legacy_scope_source(&mut prepared, target, memory)?;
    prepared.observation = PreparedSourceObservation::read(
        &prepared.location.root,
        &prepared.paths.controls,
        None,
        memory,
    )?;
    Ok(prepared)
}

/// This value can only borrow actual held exclusive guards inside enrollment.
/// It is neither serialized nor constructible from names, IDs or a bool.
pub(crate) struct LegacyEnrollmentAuthority<'a> {
    kind: LegacyScopeKind,
    directory: &'a RootedDirectory,
    artifact: &'a RootedDirectory,
    member: &'a RootedDirectory,
    writer: &'a FixedLockedFile,
    root_use: &'a FixedLockedFile,
    _family: &'a FixedLockedFile,
    _native: &'a FixedLockedFile,
    _gate: &'a FixedLockedFile,
    _confirmation: Option<&'a LegacyQuiescenceConfirmation<'a>>,
    incarnation: [u8; 32],
}
impl LegacyEnrollmentAuthority<'_> {
    pub(crate) fn directory(&self) -> &RootedDirectory {
        self.directory
    }
    pub(crate) fn artifact_directory(&self) -> &RootedDirectory {
        self.artifact
    }
    pub(crate) fn member_directory(&self) -> &RootedDirectory {
        self.member
    }
    pub(crate) fn writer_identity(&self) -> Result<FileIdentity, FixedControlError> {
        Ok(FixedFileStamp::capture(self.writer.file(), Kind::File)?.identity())
    }
    pub(crate) fn artifact_use_identity(&self) -> Result<FileIdentity, FixedControlError> {
        Ok(FixedFileStamp::capture(self.root_use.file(), Kind::File)?.identity())
    }
    pub(crate) fn artifact_use_guard(&self) -> &FixedLockedFile {
        self.root_use
    }
    pub(crate) fn proposed_artifact_incarnation(&self) -> [u8; 32] {
        self.incarnation
    }
}
fn checked_entry(
    path: &Path,
    entry: Entry,
    scratch: &mut FixedControlScratch,
    grant: &mut MutationGrant,
) -> Result<File, FixedControlError> {
    grant.take_entry()?;
    let file = locks::open_fixed_control(path, entry.kind, false, scratch)?;
    let current = FixedFileStamp::capture(&file, entry.kind)?;
    let expected = entry.stamp.ok_or_else(|| invalid(Problem::Changed))?;
    if entry.kind == Kind::Directory {
        if current.identity() != expected.identity() {
            return Err(invalid(Problem::Changed));
        }
    } else {
        expected.recheck(&file)?;
    }
    Ok(file)
}
fn lock_entry(
    path: &Path,
    entry: Entry,
    parent: &RootedDirectory,
    scratch: &mut FixedControlScratch,
    grant: &mut MutationGrant,
) -> Result<(FixedLockedFile, bool), FixedControlError> {
    grant.take_entry()?;
    let (file, created) = if let Some(stamp) = entry.stamp {
        let f = locks::open_fixed_control(path, Kind::File, true, scratch)?;
        stamp.recheck(&f)?;
        (f, false)
    } else {
        let name = path
            .file_name()
            .ok_or_else(|| invalid(Problem::InvalidRecord))?
            .as_encoded_bytes();
        (parent.create_new(name)?, true)
    };
    let guard = FixedLockedFile::try_lock(file, LockMode::Exclusive)?
        .ok_or_else(|| invalid(Problem::Busy))?;
    Ok((guard, created))
}

fn init_coordination(
    file: &File,
    image: &[u8; locks::COORDINATION_HEADER_BYTES],
    grant: &mut MutationGrant,
) -> Result<(), FixedControlError> {
    if file.metadata()?.len() != 0 {
        return Err(invalid(Problem::InvalidRecord));
    }
    write_range(file, 0, image, grant)
}
fn init_owner_coordination(
    file: &File,
    image: &[u8; locks::COORDINATION_HEADER_BYTES],
    grant: &mut MutationGrant,
) -> Result<(), FixedControlError> {
    init_coordination(file, image, grant)?;
    #[cfg(windows)]
    {
        grant.take_entries(2)?;
        locks::set_created_file_nonce(file, image[8..40].try_into().unwrap())?;
        grant.check()?;
    }
    Ok(())
}

pub(crate) struct LegacySourceOwner {
    state_stamp: FixedFileStamp,
    state_pin: File,
    gate_pin: File,
    gate_header: [u8; locks::COORDINATION_HEADER_BYTES],
    artifact_header: [u8; locks::COORDINATION_HEADER_BYTES],
    owner_header: [u8; locks::COORDINATION_HEADER_BYTES],
    commit: codec::CommitFact,
    owner: FixedLockedFile,
    staging: bool,
    pending_publication: bool,
    _root_pin: File,
    binding: Binding,
    record: Record,
    state_path: PathBuf,
    gate_path: PathBuf,
    _floor: MemoryReservation,
}
/// A closed operational source version, not program origin or deletion proof.
impl LegacySourceOwner {
    pub(crate) fn closed_version(&self) -> LegacyClosedVersion {
        LegacyClosedVersion::from_records(&self.binding, &self.record)
    }
}

impl PreparedLegacyScope {
    pub(crate) fn artifact_root(&self) -> &Path {
        &self.location.artifact
    }
    pub(crate) fn database_path(&self) -> &Path {
        &self.location.database
    }
    pub(crate) fn manifest_path(&self) -> &Path {
        &self.location.manifest
    }
}
/// Abort is explicit, fallible and admitted. No filesystem mutation occurs in
/// Drop, and a stale worker cannot reopen a newer source version.
fn transition_source(
    prepared: &mut PreparedLegacyScope,
    owner: &mut LegacySourceOwner,
    next: LegacyPhase,
    grant: &mut MutationGrant,
    memory: &CleanupMemory,
) -> Result<(), FixedControlError> {
    let mut updated = owner.record;
    updated.version = updated
        .version
        .checked_add(1)
        .ok_or_else(|| invalid(Problem::InvalidRecord))?;
    updated.phase = next;
    updated.operator_pending = false;
    updated.pending_source_stamp = None;
    let publication = prepared
        .publication
        .take()
        .ok_or_else(|| invalid(Problem::InvalidRecord))?;
    let result = with_closed_source(prepared, owner, grant, memory, &mut |authority, grant| {
        let state = authority.directory.open_existing(STATE)?;
        publication.publish(&state, owner.binding, owner.commit, updated, grant)
    });
    prepared.publication = Some(publication);
    owner.commit = result?;
    owner.record = updated;
    owner.state_stamp = FixedFileStamp::capture(&owner.state_pin, Kind::File)?;
    Ok(())
}
/// Matching producer facts may advance a genuinely closed source into effects.
/// Actual destination admission/reference exclusion remains with the consumer.
pub(crate) fn begin_legacy_retirement(
    prepared: &mut PreparedLegacyScope,
    owner: &mut LegacySourceOwner,
    association: &super::maintenance_legacy_association::LegacyAssociation,
    grant: &mut MutationGrant,
    memory: &CleanupMemory,
) -> Result<(), FixedControlError> {
    if owner.is_administrative()
        || owner.record.phase != LegacyPhase::Preparing
        || owner.record.database != Some(association.database_stamp())
        || owner.record.manifest != Some(association.manifest_stamp())
        || owner.record.cache != association.artifact_root_identity()
    {
        return Err(invalid(Problem::Changed));
    }
    transition_source(prepared, owner, LegacyPhase::Retiring, grant, memory)
}

/// Orphan staging is an independent source scope; absent DB/manifest fields are
/// represented explicitly and cannot satisfy the pair enrollment interface.
pub(crate) struct PreparedLegacyStagingScope {
    root: PathBuf,
    staging: PathBuf,
    paths: [PathBuf; 3],
    root_stamp: FixedFileStamp,
    staging_stamp: FixedFileStamp,
    cohort_scope: [u8; 32],
    repository: FileIdentity,
    binding: super::maintenance_budget::MemoryBox<PreparedTargetBinding>,
    nonce: [u8; 32],
    owner_nonce: [u8; 32],
    coordination: [[u8; locks::COORDINATION_HEADER_BYTES]; 3],
    enrollment_waiting: bool,
    birth: Option<super::maintenance_budget::MemoryBox<PreparedSourceBirth>>,
    observation: Option<super::maintenance_budget::MemoryBox<PreparedSourceObservation>>,
    publication: Option<
        super::maintenance_budget::MemoryBox<
            super::maintenance_legacy_guard::PreparedSourcePublication,
        >,
    >,
    job: [u8; 32],
    scratch: super::maintenance_budget::MemoryBox<FixedControlScratch>,
    _floor: MemoryReservation,
}
pub(crate) struct LegacyStagingEnrollmentAuthority<'a> {
    root: &'a RootedDirectory,
    staging: &'a RootedDirectory,
    _gate: &'a FixedLockedFile,
    version: LegacyClosedVersion,
}
impl LegacyStagingEnrollmentAuthority<'_> {
    pub(crate) fn staging_directory(&self) -> &RootedDirectory {
        self.staging
    }
    pub(crate) fn closed_version(&self) -> LegacyClosedVersion {
        self.version
    }
}
// Preserve standalone value callers; joined-worker staging uses the charged
// core directly so no raw scope Result/value is copied above source observation.
#[allow(dead_code)]
pub(crate) fn prepare_legacy_staging_scope(
    target: &MaintenanceTarget,
    binding: &PreparedTargetBinding,
    staging_root: &Path,
    memory: &CleanupMemory,
) -> Result<PreparedLegacyStagingScope, FixedControlError> {
    prepare_legacy_staging_scope_boxed(target, binding, staging_root, memory)
        .map(super::maintenance_budget::MemoryBox::into_inner)
}

#[cfg(test)]
pub(crate) fn abort_legacy_staging_preparation(
    prepared: &mut PreparedLegacyStagingScope,
    owner: &mut LegacySourceOwner,
    grant: &mut MutationGrant,
    memory: &CleanupMemory,
) -> Result<(), FixedControlError> {
    if owner.record.phase != LegacyPhase::Preparing {
        return Err(invalid(Problem::InvalidRecord));
    }
    transition_staging_source(prepared, owner, LegacyPhase::Active, grant, memory)
}
fn transition_staging_source(
    prepared: &mut PreparedLegacyStagingScope,
    owner: &mut LegacySourceOwner,
    next: LegacyPhase,
    grant: &mut MutationGrant,
    memory: &CleanupMemory,
) -> Result<(), FixedControlError> {
    let mut updated = owner.record;
    updated.phase = next;
    updated.operator_pending = false;
    updated.pending_source_stamp = None;
    updated.version = updated
        .version
        .checked_add(1)
        .ok_or_else(|| invalid(Problem::InvalidRecord))?;
    let publication = prepared
        .publication
        .take()
        .ok_or_else(|| invalid(Problem::InvalidRecord))?;
    let result =
        with_closed_staging_source(prepared, owner, grant, memory, &mut |authority, grant| {
            let state = authority.root.open_existing(STAGING_STATE)?;
            publication.publish(&state, owner.binding, owner.commit, updated, grant)
        });
    prepared.publication = Some(publication);
    owner.commit = result?;
    owner.record = updated;
    owner.state_stamp = FixedFileStamp::capture(&owner.state_pin, Kind::File)?;
    Ok(())
}
pub(crate) fn begin_legacy_staging_retirement(
    prepared: &mut PreparedLegacyStagingScope,
    owner: &mut LegacySourceOwner,
    facts: &super::maintenance_legacy_staging::StagingAssociation,
    grant: &mut MutationGrant,
    memory: &CleanupMemory,
) -> Result<(), FixedControlError> {
    if owner.record.phase != LegacyPhase::Preparing
        || facts.root_identity() != owner.record.member
        || facts.repository_identity() != owner.binding.repository
        || facts.source_context() != owner.closed_version().context_digest()
    {
        return Err(invalid(Problem::Changed));
    }
    transition_staging_source(prepared, owner, LegacyPhase::Retiring, grant, memory)
}

#[cfg(test)]
mod tests;

impl PreparedLegacyScope {
    pub(crate) fn has_accepted_job(
        &mut self,
        memory: &CleanupMemory,
    ) -> Result<bool, FixedControlError> {
        if !self.binding.is_current()? {
            return Ok(false);
        }
        let Some(accepted) =
            accepted_source_observation(&self.location.root, &self.paths.controls, memory)?
        else {
            return Ok(false);
        };
        let (binding, record) = *accepted;
        if self.location.kind == LegacyScopeKind::ManagedAdministration {
            return Ok(binding.kind == self.location.kind
                && binding.root == self.captured.entries[0].stamp.unwrap().identity()
                && record.cache == self.captured.entries[2].stamp.unwrap().identity()
                && record.confirmation == self.captured.controls.cohort_scope
                && matches!(record.phase, LegacyPhase::Preparing | LegacyPhase::Active));
        }
        if binding.kind != self.location.kind
            || binding.key != self.location.key
            || binding.root != self.captured.entries[0].stamp.unwrap().identity()
            || self.captured.entries[3]
                .stamp
                .is_some_and(|s| record.member != s.identity())
            || (self.captured.entries[3].stamp.is_none() && record.phase != LegacyPhase::Retiring)
            || (self.location.kind == LegacyScopeKind::ManagedGeneration
                && record.member_name[..record.member_len]
                    != self.location.member_name[..self.location.member_len])
            || record.cache != self.captured.entries[2].stamp.unwrap().identity()
        {
            return Ok(false);
        }
        let same = record.database == self.captured.entries[4].stamp
            && record.manifest == self.captured.entries[5].stamp;
        Ok(match record.phase {
            LegacyPhase::Preparing => same,
            LegacyPhase::Retiring => true,
            LegacyPhase::Active => {
                same && record.operator_pending
                    && record.confirmation == self.binding.digest()
                    && record.pending_source_stamp == self.captured.entries[2].stamp
            }
            LegacyPhase::Removed => false,
        })
    }
}
impl PreparedLegacyStagingScope {}

// Preserve the existing value API for standalone callers; worker preparation
// returns the charged opaque cohort directly without copying its raw Result.
#[allow(dead_code)]
pub(crate) fn observe_accepted_root_cohort(
    target: &MaintenanceTarget,
    binding: &PreparedTargetBinding,
    memory: &CleanupMemory,
) -> Result<Option<AcceptedLegacyRootCohort>, FixedControlError> {
    observe_accepted_root_cohort_boxed(target, binding, memory)
        .map(|cohort| cohort.map(super::maintenance_budget::MemoryBox::into_inner))
}

pub(crate) fn with_legacy_enrollment<R>(
    prepared: &mut PreparedLegacyScope,
    confirmation: Option<&LegacyQuiescenceConfirmation<'_>>,
    grant: &mut MutationGrant,
    memory: &CleanupMemory,
    apply: &mut impl FnMut(
        &LegacyEnrollmentAuthority<'_>,
        &mut MutationGrant,
    ) -> Result<R, FixedControlError>,
) -> Result<(R, LegacySourceOwner), FixedControlError> {
    enrollment::enroll(
        prepared,
        enrollment::Request {
            confirmation,
            cohort: None,
            automatic: None,
        },
        grant,
        memory,
        apply,
    )
}
pub(crate) fn with_legacy_enrollment_in_cohort<R>(
    prepared: &mut PreparedLegacyScope,
    cohort: &AcceptedLegacyRootCohort,
    grant: &mut MutationGrant,
    memory: &CleanupMemory,
    apply: &mut impl FnMut(
        &LegacyEnrollmentAuthority<'_>,
        &mut MutationGrant,
    ) -> Result<R, FixedControlError>,
) -> Result<(R, LegacySourceOwner), FixedControlError> {
    enrollment::enroll(
        prepared,
        enrollment::Request {
            confirmation: None,
            cohort: Some(cohort),
            automatic: None,
        },
        grant,
        memory,
        apply,
    )
}
impl LegacySourceOwner {
    pub(crate) fn is_administrative(&self) -> bool {
        self.binding.kind == LegacyScopeKind::ManagedAdministration
    }
}

#[cfg(test)]
pub(crate) fn with_legacy_staging_enrollment<R>(
    prepared: &mut PreparedLegacyStagingScope,
    confirmation: Option<&LegacyQuiescenceConfirmation<'_>>,
    grant: &mut MutationGrant,
    memory: &CleanupMemory,
    apply: &mut impl FnMut(
        &LegacyStagingEnrollmentAuthority<'_>,
        &mut MutationGrant,
    ) -> Result<R, FixedControlError>,
) -> Result<(R, LegacySourceOwner), FixedControlError> {
    staging_enrollment::enroll(prepared, confirmation, None, grant, memory, apply)
}
pub(crate) fn with_legacy_staging_enrollment_in_cohort<R>(
    prepared: &mut PreparedLegacyStagingScope,
    cohort: &AcceptedLegacyRootCohort,
    grant: &mut MutationGrant,
    memory: &CleanupMemory,
    apply: &mut impl FnMut(
        &LegacyStagingEnrollmentAuthority<'_>,
        &mut MutationGrant,
    ) -> Result<R, FixedControlError>,
) -> Result<(R, LegacySourceOwner), FixedControlError> {
    staging_enrollment::enroll(prepared, None, Some(cohort), grant, memory, apply)
}

pub(crate) fn finish_legacy_staging_cohort(
    prepared: &mut PreparedLegacyStagingScope,
    owner: &mut LegacySourceOwner,
    done: &super::maintenance_legacy_engine::LegacyStagingCohortDone,
    grant: &mut MutationGrant,
    memory: &CleanupMemory,
) -> Result<(), FixedControlError> {
    if owner.record.phase != LegacyPhase::Retiring
        || !owner
            .closed_version()
            .same_job_source(done.original_source())
        || done.directory_stamp().identity() != owner.record.member
    {
        return Err(invalid(Problem::Changed));
    }
    with_closed_staging_source(prepared, owner, grant, memory, &mut |authority, grant| {
        grant.take_entry()?;
        done.directory_stamp()
            .recheck(&authority.staging_directory().pin_handle()?)?;
        Ok(())
    })?;
    transition_staging_source(prepared, owner, LegacyPhase::Removed, grant, memory)
}

impl super::maintenance_ownership::administrative_coverage_seal::Sealed
    for LegacyEnrollmentAuthority<'_>
{
}
impl super::maintenance_ownership::AdministrativeCoverageAuthority
    for LegacyEnrollmentAuthority<'_>
{
    fn directory(&self) -> &RootedDirectory {
        self.directory()
    }
    fn artifact_directory(&self) -> &RootedDirectory {
        self.artifact_directory()
    }
    fn writer_identity(&self) -> Result<FileIdentity, FixedControlError> {
        self.writer_identity()
    }
    fn artifact_use_identity(&self) -> Result<FileIdentity, FixedControlError> {
        self.artifact_use_identity()
    }
    fn proposed_artifact_incarnation(&self) -> [u8; 32] {
        self.proposed_artifact_incarnation()
    }
    fn is_administrative(&self) -> bool {
        self.kind == LegacyScopeKind::ManagedAdministration
    }
}

pub(crate) fn reopen_completed_legacy_staging(
    prepared: &mut PreparedLegacyStagingScope,
    owner: &mut LegacySourceOwner,
    grant: &mut MutationGrant,
    memory: &CleanupMemory,
) -> Result<(), FixedControlError> {
    if owner.record.phase != LegacyPhase::Removed {
        return Err(invalid(Problem::Changed));
    }
    transition_staging_source(prepared, owner, LegacyPhase::Active, grant, memory)
}

fn raw_coordination(
    file: &File,
) -> Result<[u8; locks::COORDINATION_HEADER_BYTES], FixedControlError> {
    let mut header = [0; locks::COORDINATION_HEADER_BYTES];
    locks::read_fixed_range(file, 0, &mut header)?;
    Ok(header)
}
impl PreparedLegacyScope {
    pub(crate) fn prepare_transition(
        &mut self,
        owner: &LegacySourceOwner,
        next: LegacyPhase,
        memory: &CleanupMemory,
    ) -> Result<(), FixedControlError> {
        if !owner.is_current(memory)? {
            return Err(invalid(Problem::Changed));
        }
        let mut after = owner.record;
        after.phase = next;
        after.operator_pending = false;
        after.pending_source_stamp = None;
        after.version = after
            .version
            .checked_add(1)
            .ok_or_else(|| invalid(Problem::InvalidRecord))?;
        self.publication = Some(
            super::maintenance_legacy_guard::PreparedSourcePublication::prepare(
                owner.binding,
                owner.commit,
                after,
                memory,
            )?,
        );
        Ok(())
    }
}
impl PreparedLegacyStagingScope {
    pub(crate) fn prepare_transition(
        &mut self,
        owner: &LegacySourceOwner,
        next: LegacyPhase,
        memory: &CleanupMemory,
    ) -> Result<(), FixedControlError> {
        if !owner.is_current(memory)? {
            return Err(invalid(Problem::Changed));
        }
        let mut after = owner.record;
        after.phase = next;
        after.operator_pending = false;
        after.pending_source_stamp = None;
        after.version = after
            .version
            .checked_add(1)
            .ok_or_else(|| invalid(Problem::InvalidRecord))?;
        self.publication = Some(
            super::maintenance_legacy_guard::PreparedSourcePublication::prepare(
                owner.binding,
                owner.commit,
                after,
                memory,
            )?,
        );
        Ok(())
    }
}

/// A separate upgraded-protocol lane. No user permission or root cohort is
/// fabricated: the actual guarded-creation E capability is verified under the
/// same real writer/native/root guards before any source-state publication.
pub(crate) fn with_legacy_enrollment_automatic<R>(
    prepared: &mut PreparedLegacyScope,
    automatic: &mut super::maintenance_ownership::PreparedAutomaticDirect,
    grant: &mut MutationGrant,
    memory: &CleanupMemory,
    apply: &mut impl FnMut(
        &LegacyEnrollmentAuthority<'_>,
        &mut MutationGrant,
    ) -> Result<R, FixedControlError>,
) -> Result<(R, LegacySourceOwner), FixedControlError> {
    enrollment::enroll(
        prepared,
        enrollment::Request {
            confirmation: None,
            cohort: None,
            automatic: Some(automatic),
        },
        grant,
        memory,
        apply,
    )
}

fn existing_coordination_nonce(path: &Path) -> Result<Option<[u8; 32]>, FixedControlError> {
    let parent = path
        .parent()
        .ok_or_else(|| invalid(Problem::InvalidRecord))?;
    let root = RootedDirectory::open_readonly_root(
        parent,
        locks::path_identity(parent).map_err(|_| invalid(Problem::Changed))?,
    )?;
    let file = match root.open_readonly_file(
        path.file_name()
            .ok_or_else(|| invalid(Problem::InvalidRecord))?
            .as_encoded_bytes(),
    ) {
        Ok(f) => f,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(e.into()),
    };
    locks::read_coordination_incarnation(&file).map_err(|_| invalid(Problem::InvalidRecord))
}

#[cfg(test)]
#[path = "maintenance_legacy_bootstrap/tests/source_recovery_tests.rs"]
mod source_recovery_tests;

#[cfg(test)]
#[path = "maintenance_legacy_bootstrap/tests/cohort_preparation_layout_tests.rs"]
mod cohort_preparation_layout_tests;

#[cfg(test)]
#[path = "maintenance_legacy_bootstrap/tests/retained_source_observation_layout_tests.rs"]
mod retained_source_observation_layout_tests;

#[cfg(test)]
#[path = "maintenance_legacy_bootstrap/tests/staging_scope_layout_tests.rs"]
mod staging_scope_layout_tests;
