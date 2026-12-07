//! Joined-worker legacy orchestration. Only prebound short work enters the real
//! execution permit; source/profile preparation and disposal remain offpermit.
mod bootstrap;
mod native;
mod state;
mod work;

#[cfg(test)]
use bootstrap::active::active_generation;
pub(crate) use bootstrap::prepare_bootstrap_work;
pub(crate) use native::prepare_native_work;
pub(crate) use work::finish_work;

use crate::storage::inventory::MaintenanceTarget;
use crate::storage::maintenance::collection::candidate::CandidateReport;
use crate::storage::maintenance::collection::scheduler::LegacyQuiescenceConfirmation;
use crate::storage::maintenance::lifecycle::generation_gate::receipts::origin::name::ORIGIN_NAME;
use std::path::PathBuf;
use {
    crate::storage::locks, crate::storage::locks::FixedControlError,
    crate::storage::locks::FixedControlKind, crate::storage::locks::FixedControlProblem,
    crate::storage::locks::FixedFileStamp, crate::storage::locks::RootedDirectory,
};
use {
    crate::storage::maintenance::collection::budget::CleanupMemory,
    crate::storage::maintenance::collection::budget::MemoryBox,
    crate::storage::maintenance::collection::budget::MemoryReservation,
    crate::storage::maintenance::collection::budget::MutationGrant,
};
use {
    crate::storage::maintenance::legacy::bootstrap as source,
    crate::storage::maintenance::legacy::bootstrap::LegacyClosedVersion,
    crate::storage::maintenance::legacy::bootstrap::LegacyScope,
    crate::storage::maintenance::legacy::bootstrap::LegacySourceOwner,
    crate::storage::maintenance::legacy::bootstrap::PreparedLegacyScope,
};
use {
    crate::storage::maintenance::lifecycle::admission::prepare_canonical,
    crate::storage::maintenance::lifecycle::admission::PreparedTargetBinding,
};
use {
    crate::storage::maintenance::lifecycle::ownership::ReferenceDomain,
    crate::storage::maintenance::lifecycle::ownership::ReferenceEpoch,
};
#[track_caller]
fn invalid() -> FixedControlError {
    #[cfg(test)]
    if std::env::var_os("CGRAPH_CLEANUP_TRACE").is_some() {
        eprintln!(
            "legacy preparation invalid at {}",
            std::panic::Location::caller()
        );
    }
    FixedControlError::Invalid(FixedControlProblem::InvalidRecord)
}
#[derive(Default)]
pub(crate) struct LegacyPreparationState {
    interest: bool,
    operator_required: bool,
    request_metadata: Option<(
        u64,
        Option<crate::storage::maintenance::lifecycle::admission::LegacyConfirmationSource>,
    )>,
    staging: Option<MemoryBox<StagingJob>>,
    native: crate::storage::maintenance::legacy::generations_engine::LegacyNativePreparationState,
}
enum Action {
    Native(MemoryBox<crate::storage::maintenance::legacy::generations_engine::LegacyNativeWork>),
    Pending,
    Staging(MemoryBox<StagingWork>),
    Enrollment(EnrollmentWork),
    Administration(AdministrativeWork),
}
struct EnrollmentWork {
    scope: MemoryBox<PreparedLegacyScope>,
    owner: Option<LegacySourceOwner>,
    needs_confirmation: bool,
}
struct AdministrativeWork {
    enrollment: EnrollmentWork,
    coverage: Option<
        MemoryBox<crate::storage::maintenance::lifecycle::ownership::PreparedLegacyCoverage>,
    >,
    covered: bool,
}

type Preparation = Result<Option<MemoryBox<LegacyWork>>, FixedControlError>;

pub(crate) struct LegacyWork {
    action: Action,
    memory: CleanupMemory,
    report: CandidateReport,
    _floor: MemoryReservation,
}
pub(crate) fn is_legacy_payload(payload: &[u8]) -> bool {
    payload.starts_with(b"CGLEG001") || payload.starts_with(b"CGLGEN01")
}
/// Shared slot dispatch entry. Dataset roles are prepared only after future-use
/// coverage and the accepted physical root cohort are both available.
#[allow(clippy::too_many_arguments)]
pub(crate) fn prepare_work(
    target: &MaintenanceTarget,
    binding: &PreparedTargetBinding,
    domain: &ReferenceDomain,
    expected: &ReferenceEpoch,
    state: &mut LegacyPreparationState,
    memory: &CleanupMemory,
    cancel: &dyn Fn() -> bool,
) -> Result<Option<MemoryBox<LegacyWork>>, FixedControlError> {
    if cancel() {
        return Ok(None);
    }
    let cohort =
        crate::storage::maintenance::legacy::generations_engine::prepare_root_cohort_boxed(
            target, binding, memory,
        )?;
    let origin = staging_origin(target, domain, expected, memory)?;
    let metadata = staging_metadata(target, &origin, memory)?;
    let header = boxed_staging_header(&metadata, memory)?;
    let native_mode = metadata
        .payload()
        .filter(|p| crate::storage::maintenance::legacy::generations_engine::is_native_payload(p))
        .map(crate::storage::maintenance::legacy::generations_engine::native_payload_mode)
        .transpose()?;
    let native = metadata
        .payload()
        .is_some_and(crate::storage::maintenance::legacy::generations_engine::is_native_payload)
        || header
            .as_ref()
            .is_some_and(|h| h.kind() == stream::LegacyStreamKind::Association);
    drop(metadata);
    if native {
        let mode = if let Some(mode) = native_mode {
            mode
        } else if header
            .as_ref()
            .and_then(|h| h.source_version())
            .is_some_and(|s| {
                locks::path_identity(&target.state_root).ok() == Some(s.root_identity())
            })
        {
            crate::storage::maintenance::legacy::generations_engine::LegacyNativeScope::DefaultDirect
        } else {
            crate::storage::maintenance::legacy::generations_engine::LegacyNativeScope::ManagedGeneration
        };
        return prepare_native_work(
            target, binding, domain, expected, state, mode, memory, cancel,
        );
    }
    if let Some(cohort) = cohort {
        if let Some(work) = prepare_staging_work(
            target, binding, domain, expected, state, cohort, memory, cancel,
        )? {
            return Ok(Some(work));
        }
    }
    prepare_native_work(
        target,
        binding,
        domain,
        expected,
        state,
        crate::storage::maintenance::legacy::generations_engine::LegacyNativeScope::DefaultDirect,
        memory,
        cancel,
    )
}
pub(crate) struct LegacyStagingCohortLeaf {
    association: crate::storage::maintenance::legacy::staging::StagingAssociation,
    certificate: crate::storage::maintenance::legacy::staging::StagingPayloadCertificate,
    original_source: crate::storage::maintenance::legacy::bootstrap::LegacyClosedVersion,
}
impl LegacyStagingCohortLeaf {
    pub(crate) fn association(
        &self,
    ) -> &crate::storage::maintenance::legacy::staging::StagingAssociation {
        &self.association
    }
    pub(crate) fn certificate(
        &self,
    ) -> &crate::storage::maintenance::legacy::staging::StagingPayloadCertificate {
        &self.certificate
    }
    pub(crate) fn original_source(
        &self,
    ) -> &crate::storage::maintenance::legacy::bootstrap::LegacyClosedVersion {
        &self.original_source
    }
}

use crate::storage::maintenance::legacy::staging;
use crate::storage::maintenance::legacy::stream;
use staging::ReplayStagingCertificates;

struct StagingJob {
    scope: MemoryBox<source::PreparedLegacyStagingScope>,
    owner: Option<LegacySourceOwner>,
    root: RootedDirectory,
    original: Option<LegacyClosedVersion>,
    projection: Option<MemoryBox<staging::StagingProjection>>,
    pending: Option<MemoryBox<staging::StagingProjectionBatch>>,
    seal: Option<staging::StagingAssociation>,
    _floor: MemoryReservation,
}
// These fixed effect descriptors are retained in charged work and consumed without allocation under authority.
#[allow(clippy::large_enum_variant)]
enum StagingAction {
    Recover,
    Enroll(MemoryBox<source::AcceptedLegacyRootCohort>),
    Stream(MemoryBox<stream::PreparedLegacyStreamStep>),
    Retire(staging::StagingAssociation),
    Leaf(MemoryBox<staging::PreparedStagingLeaf>),
    Reopen(LegacyStagingCohortDone),
    Activate,
}
struct StagingWork {
    job: Option<MemoryBox<StagingJob>>,
    action: StagingAction,
    result: MemoryBox<Option<stream::CommittedLegacyStreamStep>>,
}
fn staging_error(error: staging::StagingIssue) -> FixedControlError {
    #[cfg(test)]
    if std::env::var_os("CGRAPH_CLEANUP_TRACE").is_some() {
        eprintln!("legacy staging validation rejected: {error:?}");
    }
    match error {
        staging::StagingIssue::Resource(e) => FixedControlError::Resource(e),
        staging::StagingIssue::Io(kind) => FixedControlError::Io(std::io::Error::from(kind)),
        _ => invalid(),
    }
}
fn staging_trace(operation: &str, error: FixedControlError) -> FixedControlError {
    #[cfg(test)]
    if std::env::var_os("CGRAPH_CLEANUP_TRACE").is_some() {
        eprintln!("legacy staging {operation}: {error:?}");
    }
    let _ = operation;
    error
}
impl StagingWork {
    fn advance(
        &mut self,
        memory: &CleanupMemory,
        grant: &mut MutationGrant,
    ) -> Result<(), FixedControlError> {
        let job: &mut StagingJob = self.job.as_mut().ok_or_else(invalid)?;
        match &mut self.action {
            StagingAction::Recover => {
                job.scope
                    .recover_publication(job.owner.as_mut(), grant, memory)?;
            }
            StagingAction::Enroll(cohort) => {
                match source::with_legacy_staging_enrollment_in_cohort(
                    &mut job.scope,
                    cohort,
                    grant,
                    memory,
                    &mut |_, _| Ok(()),
                ) {
                    Ok((_, owner)) => {
                        job.original = Some(owner.closed_version());
                        job.owner = Some(owner);
                    }
                    Err(FixedControlError::Invalid(FixedControlProblem::Busy))
                        if job.scope.enrollment_pending() => {}
                    Err(e) => return Err(e),
                }
            }
            StagingAction::Stream(step) => {
                *self.result = Some(step.advance(grant)?);
            }
            StagingAction::Retire(association) => {
                source::begin_legacy_staging_retirement(
                    &mut job.scope,
                    job.owner.as_mut().ok_or_else(invalid)?,
                    association,
                    grant,
                    memory,
                )?;
            }
            StagingAction::Leaf(leaf) => {
                leaf.with_admitted(
                    &mut job.scope,
                    job.owner.as_ref().ok_or_else(invalid)?,
                    grant,
                    3,
                    memory,
                    &mut |actual, grant| {
                        grant.check_time()?;
                        actual
                            .source_parent()
                            .unlink_file(actual.name(), actual.payload_identity())?;
                        grant.check_time()?;
                        actual.source_parent().sync_namespace()?;
                        Ok(())
                    },
                )?;
            }
            StagingAction::Activate => {
                source::reopen_completed_legacy_staging(
                    &mut job.scope,
                    job.owner.as_mut().ok_or_else(invalid)?,
                    grant,
                    memory,
                )?;
            }
            StagingAction::Reopen(done) => {
                source::finish_legacy_staging_cohort(
                    &mut job.scope,
                    job.owner.as_mut().ok_or_else(invalid)?,
                    done,
                    grant,
                    memory,
                )?;
            }
        }
        Ok(())
    }
    fn finish(&mut self, state: &mut LegacyPreparationState) -> Result<(), FixedControlError> {
        if let Some(stream::CommittedLegacyStreamStep::Checkpoint { ack, .. }) = self.result.take()
        {
            let job: &mut StagingJob = self.job.as_mut().ok_or_else(invalid)?;
            if let Some(batch) = job.pending.as_ref() {
                if batch.checkpoint.digest() != ack {
                    return Err(invalid());
                }
                job.projection
                    .as_mut()
                    .ok_or_else(invalid)?
                    .acknowledge(ack)
                    .map_err(staging_error)?;
                job.pending = None;
            }
        }
        if matches!(self.action, StagingAction::Activate)
            || matches!(self.action, StagingAction::Recover)
                && self
                    .job
                    .as_ref()
                    .and_then(|j| j.owner.as_ref())
                    .is_some_and(|o| {
                        o.closed_version().phase()
                            == crate::storage::maintenance::legacy::guard::LegacyPhase::Active
                    })
        {
            drop(self.job.take());
            state.staging = None;
        } else {
            state.staging = self.job.take();
        }
        Ok(())
    }
}
#[inline(never)]
fn staging_work(
    job: MemoryBox<StagingJob>,
    action: StagingAction,
    memory: &CleanupMemory,
) -> Result<Option<MemoryBox<LegacyWork>>, FixedControlError> {
    let floor = memory
        .reserve(std::mem::size_of::<LegacyWork>() + 8192)
        .map_err(FixedControlError::Resource)?;
    let staging = MemoryBox::new(
        StagingWork {
            job: Some(job),
            action,
            result: MemoryBox::new(None, memory).map_err(FixedControlError::Resource)?,
        },
        memory,
    )
    .map_err(FixedControlError::Resource)?;
    MemoryBox::new(
        LegacyWork {
            action: Action::Staging(staging),
            memory: memory.clone(),
            report: CandidateReport {
                pending: true,
                ..CandidateReport::default()
            },
            _floor: floor,
        },
        memory,
    )
    .map(Some)
    .map_err(FixedControlError::Resource)
}
#[inline(never)]
fn staging_step(
    target: &MaintenanceTarget,
    scope: &crate::storage::maintenance::lifecycle::admission::RootOriginBinding,
    action: stream::LegacyStreamAction,
    memory: &CleanupMemory,
) -> Result<MemoryBox<stream::PreparedLegacyStreamStep>, FixedControlError> {
    stream::prepare_legacy_stream_step(target, scope, action, memory)
}

#[inline(never)]
pub(crate) fn staging_origin(
    target: &MaintenanceTarget,
    domain: &ReferenceDomain,
    expected: &ReferenceEpoch,
    memory: &CleanupMemory,
) -> Result<crate::storage::maintenance::lifecycle::admission::RootOriginBinding, FixedControlError>
{
    let canonical = prepare_canonical(target, domain, expected, memory)?;
    Ok(canonical.origin_scope())
}
#[inline(never)]
pub(crate) fn staging_metadata(
    target: &MaintenanceTarget,
    scope: &crate::storage::maintenance::lifecycle::admission::RootOriginBinding,
    memory: &CleanupMemory,
) -> Result<
    MemoryBox<crate::storage::maintenance::lifecycle::admission::PreparedPrivateMetadata>,
    FixedControlError,
> {
    crate::storage::maintenance::lifecycle::admission::prepare_private_metadata_boxed(
        target, scope, memory,
    )
}

#[inline(never)]
fn boxed_staging_header(
    metadata: &crate::storage::maintenance::lifecycle::admission::PreparedPrivateMetadata,
    memory: &CleanupMemory,
) -> Result<Option<MemoryBox<stream::LegacyStreamHeader>>, FixedControlError> {
    metadata
        .payload()
        .and_then(|payload| stream::LegacyStreamHeader::decode(payload).ok())
        .map(|header| MemoryBox::new(header, memory).map_err(FixedControlError::Resource))
        .transpose()
}
#[inline(never)]
fn boxed_staging_source_scope(
    target: &MaintenanceTarget,
    binding: &PreparedTargetBinding,
    path: &std::path::Path,
    memory: &CleanupMemory,
) -> Result<MemoryBox<source::PreparedLegacyStagingScope>, FixedControlError> {
    source::prepare_legacy_staging_scope_boxed(target, binding, path, memory)
}

#[allow(clippy::too_many_arguments)]
#[inline(never)]
fn prepare_staging_work(
    target: &MaintenanceTarget,
    binding: &PreparedTargetBinding,
    domain: &ReferenceDomain,
    expected: &ReferenceEpoch,
    state: &mut LegacyPreparationState,
    cohort: MemoryBox<source::AcceptedLegacyRootCohort>,
    memory: &CleanupMemory,
    cancel: &dyn Fn() -> bool,
) -> Result<Option<MemoryBox<LegacyWork>>, FixedControlError> {
    let _temporary = memory.reserve(65536).map_err(FixedControlError::Resource)?;
    let scope = staging_origin(target, domain, expected, memory)?;
    let metadata = staging_metadata(target, &scope, memory)?;
    let header = boxed_staging_header(&metadata, memory)?;
    if header
        .as_ref()
        .is_some_and(|h| h.kind() != stream::LegacyStreamKind::Staging)
    {
        return Ok(None);
    }
    if state.staging.is_none() {
        state.staging = prepare_staging_job(target, binding, &cohort, header.as_deref(), memory)?;
        if state.staging.is_none() {
            return Ok(None);
        }
    }
    let job = state.staging.take().ok_or_else(invalid)?;
    continue_staging_work(target, job, cohort, scope, metadata, header, memory, cancel)
}

#[inline(never)]
fn prepare_staging_job(
    target: &MaintenanceTarget,
    binding: &PreparedTargetBinding,
    cohort: &source::AcceptedLegacyRootCohort,
    header: Option<&stream::LegacyStreamHeader>,
    memory: &CleanupMemory,
) -> Result<Option<MemoryBox<StagingJob>>, FixedControlError> {
    let path = target.state_root.join("native-staging");
    let identity = match locks::path_identity(&path) {
        Ok(id) => id,
        Err(_) if !path.exists() => return Ok(None),
        Err(_) => return Err(invalid()),
    };
    let root = RootedDirectory::open_readonly_root(&path, identity)?;
    let mut source_scope = boxed_staging_source_scope(target, binding, &path, memory)
        .map_err(|e| staging_trace("scope preparation", e))?;
    source_scope
        .prepare_enrollment_in_cohort(cohort, memory)
        .map_err(|e| staging_trace("cohort enrollment preparation", e))?;
    let actual = source::observe_legacy_staging_source_version(&mut source_scope, memory)
        .map_err(|e| staging_trace("source version observation", e))?;
    let owner = match actual {
        Some(_) if source_scope.publication_recovery_pending() => None,
        Some(actual) => Some(
            source::reopen_legacy_staging_owner(&mut source_scope, &actual, memory)
                .map_err(|e| staging_trace("owner reopen", e))?,
        ),
        None => None,
    };
    if owner.is_none() {
        let mut known = false;
        let mut scratch = [0; 4096];
        root.visit_entries(&mut scratch, &mut |name| {
            known |= staging::staging_profile(name).is_some();
            Ok(())
        })?;
        if !known {
            return Ok(None);
        }
    }
    let original = header.and_then(|h| h.source_version()).or(actual);
    if let (Some(original), Some(owner)) = (original, owner.as_ref()) {
        if !owner.closed_version().same_job_source(&original) {
            return Err(invalid());
        }
    }
    let job = MemoryBox::new(
        StagingJob {
            scope: source_scope,
            owner,
            root,
            original,
            projection: None,
            pending: None,
            seal: None,
            _floor: memory
                .reserve(std::mem::size_of::<StagingJob>() + 32768)
                .map_err(FixedControlError::Resource)?,
        },
        memory,
    )
    .map_err(FixedControlError::Resource)?;
    Ok(Some(job))
}

#[inline(never)]
#[allow(clippy::too_many_arguments)]
fn continue_staging_work(
    target: &MaintenanceTarget,
    mut job: MemoryBox<StagingJob>,
    cohort: MemoryBox<source::AcceptedLegacyRootCohort>,
    scope: crate::storage::maintenance::lifecycle::admission::RootOriginBinding,
    metadata: MemoryBox<crate::storage::maintenance::lifecycle::admission::PreparedPrivateMetadata>,
    header: Option<MemoryBox<stream::LegacyStreamHeader>>,
    memory: &CleanupMemory,
    cancel: &dyn Fn() -> bool,
) -> Result<Option<MemoryBox<LegacyWork>>, FixedControlError> {
    let recovering = {
        let job = &mut *job;
        job.scope
            .refresh_publication_recovery(memory, job.owner.as_ref())
            .map_err(|e| staging_trace("publication recovery preparation", e))?
    };
    if recovering {
        return staging_work(job, StagingAction::Recover, memory);
    }
    if job.owner.is_none() {
        job.scope.refresh_enrollment_preparation(memory)?;
        return staging_work(job, StagingAction::Enroll(cohort), memory);
    }
    if !job.owner.as_ref().ok_or_else(invalid)?.is_current(memory)? {
        return Err(staging_trace("retained owner changed", invalid()));
    }
    let original = job.original.ok_or_else(invalid)?;
    if let Some(header) = header.as_ref() {
        if header
            .source_version()
            .is_none_or(|s| !s.same_job_source(&original))
            || header.context_digest() != original.context_digest()
        {
            return Err(invalid());
        }
    } else {
        if job
            .owner
            .as_ref()
            .ok_or_else(invalid)?
            .closed_version()
            .phase()
            == crate::storage::maintenance::legacy::guard::LegacyPhase::Removed
        {
            if crate::storage::maintenance::collection::candidate::idle_control_cursor(
                metadata.payload().ok_or_else(invalid)?,
                scope,
            )
            .map_err(|_| invalid())?
            .is_none()
                || metadata.stream_len() != 0
            {
                return Err(invalid());
            }
            {
                let StagingJob { scope, owner, .. } = &mut *job;
                scope.prepare_transition(
                    owner.as_ref().ok_or_else(invalid)?,
                    crate::storage::maintenance::legacy::guard::LegacyPhase::Active,
                    memory,
                )?;
            }
            return staging_work(job, StagingAction::Activate, memory);
        }
        if metadata.stream_len() != 0 {
            return Err(invalid());
        }
        let cursor = crate::storage::maintenance::collection::candidate::idle_control_cursor(
            metadata.payload().ok_or_else(invalid)?,
            scope,
        )
        .map_err(|_| invalid())?
        .ok_or_else(invalid)?
        .encode();
        drop(metadata);
        let action = stream::LegacyStreamAction::start_staging(cursor, original, memory)?;
        return staging_work(
            job,
            StagingAction::Stream(staging_step(target, &scope, action, memory)?),
            memory,
        );
    }
    let header = header.unwrap();
    if job
        .owner
        .as_ref()
        .ok_or_else(invalid)?
        .closed_version()
        .phase()
        == crate::storage::maintenance::legacy::guard::LegacyPhase::Removed
    {
        let action = if header.resetting() {
            stream::LegacyStreamAction::FinishReset
        } else if header.done() {
            stream::LegacyStreamAction::BeginReset
        } else {
            return Err(invalid());
        };
        drop(metadata);
        return staging_work(
            job,
            StagingAction::Stream(staging_step(target, &scope, action, memory)?),
            memory,
        );
    }
    let seal = {
        let replay = stream::LegacyStreamReplay::new(
            &metadata,
            &original,
            original.context_digest(),
            memory,
        )?;
        replay.staging_seal()?
    };
    if let Some(seal) = seal {
        return prepare_sealed_staging_work(
            target, job, scope, metadata, header, original, seal, memory, cancel,
        );
    }
    prepare_staging_projection(
        target, job, scope, metadata, header, original, memory, cancel,
    )
}

#[inline(never)]
#[allow(clippy::too_many_arguments)]
fn prepare_sealed_staging_work(
    target: &MaintenanceTarget,
    mut job: MemoryBox<StagingJob>,
    scope: crate::storage::maintenance::lifecycle::admission::RootOriginBinding,
    metadata: MemoryBox<crate::storage::maintenance::lifecycle::admission::PreparedPrivateMetadata>,
    header: MemoryBox<stream::LegacyStreamHeader>,
    original: LegacyClosedVersion,
    seal: staging::StagingAssociation,
    memory: &CleanupMemory,
    cancel: &dyn Fn() -> bool,
) -> Result<Option<MemoryBox<LegacyWork>>, FixedControlError> {
    let replay =
        stream::LegacyStreamReplay::new(&metadata, &original, original.context_digest(), memory)?;
    authenticate_staging_membership(&replay, &seal, &original, &job.root, memory, cancel)
        .map_err(|e| staging_trace("sealed membership authentication", e))?;
    if !header.done() {
        drop(metadata);
        return staging_work(
            job,
            StagingAction::Stream(staging_step(
                target,
                &scope,
                stream::LegacyStreamAction::Done,
                memory,
            )?),
            memory,
        );
    }
    match job
        .owner
        .as_ref()
        .ok_or_else(invalid)?
        .closed_version()
        .phase()
    {
        crate::storage::maintenance::legacy::guard::LegacyPhase::Preparing => {
            {
                let StagingJob { scope, owner, .. } = &mut *job;
                scope.prepare_transition(
                    owner.as_ref().ok_or_else(invalid)?,
                    crate::storage::maintenance::legacy::guard::LegacyPhase::Retiring,
                    memory,
                )?;
            }
            staging_work(job, StagingAction::Retire(seal), memory)
        }
        crate::storage::maintenance::legacy::guard::LegacyPhase::Retiring => {
            let mut chosen = None;
            replay
                .replay(&mut |event| {
                    if cancel() {
                        return Err(staging::StagingIssue::Cancelled);
                    }
                    if let staging::StagingReplayEvent::Payload(certificate) = event {
                        let address = certificate.witness_address();
                        match job
                            .root
                            .open_readonly_file(&address.name[..usize::from(address.name_len)])
                        {
                            Ok(file) => {
                                address
                                    .stamp
                                    .recheck(&file)
                                    .map_err(|_| staging::StagingIssue::Changed)?;
                                if chosen.is_none() {
                                    chosen = Some(certificate);
                                }
                            }
                            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
                            Err(e) => return Err(e.into()),
                        }
                    }
                    Ok(())
                })
                .map_err(staging_error)?;
            if let Some(certificate) = chosen {
                let membership = LegacyStagingCohortLeaf {
                    association: seal,
                    certificate,
                    original_source: original,
                };
                let leaf = staging::prepare_staging_leaf(
                    &membership,
                    job.owner.as_ref().ok_or_else(invalid)?,
                    &job.root,
                    memory,
                    cancel,
                )
                .map_err(staging_error)?;
                return staging_work(job, StagingAction::Leaf(leaf), memory);
            }
            let stamp =
                FixedFileStamp::capture(&job.root.pin_handle()?, FixedControlKind::Directory)?;
            let done = LegacyStagingCohortDone {
                original,
                directory: stamp,
            };
            {
                let StagingJob { scope, owner, .. } = &mut *job;
                scope.prepare_transition(
                    owner.as_ref().ok_or_else(invalid)?,
                    crate::storage::maintenance::legacy::guard::LegacyPhase::Removed,
                    memory,
                )?;
            }
            staging_work(job, StagingAction::Reopen(done), memory)
        }
        _ => Err(invalid()),
    }
}

#[inline(never)]
#[allow(clippy::too_many_arguments)]
fn prepare_staging_projection(
    target: &MaintenanceTarget,
    mut job: MemoryBox<StagingJob>,
    scope: crate::storage::maintenance::lifecycle::admission::RootOriginBinding,
    metadata: MemoryBox<crate::storage::maintenance::lifecycle::admission::PreparedPrivateMetadata>,
    header: MemoryBox<stream::LegacyStreamHeader>,
    original: LegacyClosedVersion,
    memory: &CleanupMemory,
    cancel: &dyn Fn() -> bool,
) -> Result<Option<MemoryBox<LegacyWork>>, FixedControlError> {
    let action = prepare_staging_projection_action(
        target, &mut job, &metadata, &header, original, memory, cancel,
    )?;
    // Keep the exact captured metadata that authenticated the projection.
    // The eventual guarded mutation rechecks these stamps and slot images;
    // no fresh metadata can relabel an action from an older source prefix.
    let step = stream::prepare_stream_step_from_metadata(metadata, &scope, action, memory)?;
    staging_work(job, StagingAction::Stream(step), memory)
}

#[inline(never)]
#[allow(clippy::too_many_arguments)]
fn prepare_staging_projection_action(
    target: &MaintenanceTarget,
    job: &mut StagingJob,
    metadata: &crate::storage::maintenance::lifecycle::admission::PreparedPrivateMetadata,
    header: &stream::LegacyStreamHeader,
    original: LegacyClosedVersion,
    memory: &CleanupMemory,
    cancel: &dyn Fn() -> bool,
) -> Result<stream::LegacyStreamAction, FixedControlError> {
    let replay =
        stream::LegacyStreamReplay::new(metadata, &original, original.context_digest(), memory)?;
    if job.projection.is_none() {
        if let Ok(bytes) = replay.checkpoint() {
            let checkpoint = staging::StagingProjectionCheckpoint::decode(
                bytes.as_slice().try_into().map_err(|_| invalid())?,
            )
            .map_err(staging_error)?;
            job.projection = Some(
                staging::StagingProjection::restore(
                    &job.root,
                    checkpoint,
                    original.context_digest(),
                    memory,
                )
                .map_err(staging_error)?,
            );
        }
    }
    let previous = job.projection.as_ref().map(|p| p.checkpoint());
    if job.projection.is_none() || previous.as_ref().is_some_and(|p| p.finished()) {
        let mut chosen = [0; 255];
        let mut chosen_len = 0usize;
        let mut scratch = [0; 4096];
        job.root.visit_entries(&mut scratch, &mut |name| {
            if staging::staging_profile(name).is_none()
                || previous.as_ref().is_some_and(|p| name <= p.payload_name())
                || chosen_len > 0 && name >= &chosen[..chosen_len]
            {
                return Ok(());
            }
            chosen[..name.len()].copy_from_slice(name);
            chosen_len = name.len();
            Ok(())
        })?;
        if chosen_len == 0 {
            let association = staging::associate_staging_bundle(
                &job.root,
                &target.repository_root,
                original.context_digest(),
                &replay,
                256,
                memory,
                cancel,
                &|| {
                    if job
                        .owner
                        .as_ref()
                        .ok_or(staging::StagingIssue::Changed)?
                        .is_current(memory)
                        .map_err(|_| staging::StagingIssue::Changed)?
                    {
                        Ok(())
                    } else {
                        Err(staging::StagingIssue::Changed)
                    }
                },
            )
            .map_err(staging_error)?;
            job.seal = Some(association);
        } else {
            job.projection = Some(
                staging::StagingProjection::new(
                    &job.root,
                    &chosen[..chosen_len],
                    original.context_digest(),
                    memory,
                )
                .map_err(staging_error)?,
            );
        }
    }
    if let Some(association) = job.seal {
        let mut bytes = [0; 512];
        association.encode(&mut bytes);
        let frame = stream::LegacyStreamFrame::new(
            stream::LegacyFrameKind::StagingSeal,
            original.context_digest(),
            header.sequence(),
            header.chain_digest(),
            &bytes,
            memory,
        )?;
        let action = if header.pending() {
            stream::LegacyStreamAction::FinishAppend(frame)
        } else {
            stream::LegacyStreamAction::BeginAppend(frame)
        };
        return Ok(action);
    }
    if job.pending.is_none() {
        let StagingJob {
            projection, root, ..
        } = job;
        let pending = projection
            .as_mut()
            .ok_or_else(invalid)?
            .advance(root, memory, cancel)
            .map_err(staging_error)?;
        job.pending = pending;
    }
    let batch = job.pending.as_ref().ok_or_else(invalid)?;
    let mut bytes = [0; 3072];
    let kind = header.pending_kind().unwrap_or_else(|| {
        if header.awaits_checkpoint() {
            stream::LegacyFrameKind::StagingCheckpoint
        } else if batch.certificate.is_some() {
            stream::LegacyFrameKind::StagingPayload
        } else if batch.rows[0].is_some() {
            stream::LegacyFrameKind::StagingRows
        } else {
            stream::LegacyFrameKind::StagingCheckpoint
        }
    });
    let len = match kind {
        stream::LegacyFrameKind::StagingRows => {
            let mut len = 0;
            for row in batch.rows.iter().flatten() {
                row.encode((&mut bytes[len..len + 768]).try_into().unwrap());
                len += 768;
            }
            len
        }
        stream::LegacyFrameKind::StagingPayload => {
            batch
                .certificate
                .ok_or_else(invalid)?
                .encode((&mut bytes[..768]).try_into().unwrap());
            768
        }
        stream::LegacyFrameKind::StagingCheckpoint => {
            batch
                .checkpoint
                .encode((&mut bytes[..768]).try_into().unwrap());
            768
        }
        _ => return Err(invalid()),
    };
    let frame = stream::LegacyStreamFrame::new(
        kind,
        original.context_digest(),
        header.sequence(),
        header.chain_digest(),
        &bytes[..len],
        memory,
    )?;
    let action = if header.pending() {
        stream::LegacyStreamAction::FinishAppend(frame)
    } else {
        stream::LegacyStreamAction::BeginAppend(frame)
    };
    Ok(action)
}

/// Authenticate the complete immutable certificate set and row-chain before
/// reconstructing membership from a controlled journal. Parsed facts alone
/// cannot reach this constructor: actual rooted source custody is also checked.
fn authenticate_staging_membership(
    replay: &stream::LegacyStreamReplay<'_>,
    association: &staging::StagingAssociation,
    original: &LegacyClosedVersion,
    root: &RootedDirectory,
    memory: &CleanupMemory,
    cancel: &dyn Fn() -> bool,
) -> Result<(), FixedControlError> {
    use sha2::{Digest, Sha256};
    let _floor = memory.reserve(16384).map_err(FixedControlError::Resource)?;
    if association.root_identity() != root.identity()
        || association.source_context() != original.context_digest()
    {
        return Err(invalid());
    }
    let mut digest = Sha256::new();
    let mut payloads = 0u64;
    let mut rows = 0u64;
    let mut current = None;
    let mut chain = [0u8; 32];
    let mut ordinal = 0u64;
    let mut previous = [0; 255];
    let mut previous_len = 0usize;
    replay
        .replay(&mut |event| {
            if cancel() {
                return Err(staging::StagingIssue::Cancelled);
            }
            match event {
                staging::StagingReplayEvent::Payload(certificate) => {
                    let address = certificate.witness_address();
                    let name = &address.name[..usize::from(address.name_len)];
                    if current.is_some()
                        || certificate.rows == 0
                        || certificate.source_context != association.source_context()
                        || address.parent != root.identity()
                        || previous_len > 0 && name <= &previous[..previous_len]
                    {
                        return Err(staging::StagingIssue::Unknown);
                    }
                    previous[..name.len()].copy_from_slice(name);
                    previous_len = name.len();
                    current = Some(certificate);
                    ordinal = 0;
                    chain = [0; 32];
                }
                staging::StagingReplayEvent::Row(row) => {
                    let certificate = current.as_ref().ok_or(staging::StagingIssue::Unknown)?;
                    let address = certificate.witness_address();
                    if row.ordinal != ordinal
                        || row.parent != address.parent
                        || row.name != address.name
                        || row.name_len != address.name_len
                        || row.stamp != address.stamp
                        || row.profile != address.profile
                    {
                        return Err(staging::StagingIssue::Unknown);
                    }
                    let mut bytes = [0; 768];
                    row.encode(&mut bytes);
                    let mut next = Sha256::new();
                    next.update(b"CGLegacyStagingRowChain01");
                    next.update(chain);
                    next.update(bytes);
                    chain = next.finalize().into();
                    ordinal = ordinal
                        .checked_add(1)
                        .ok_or(staging::StagingIssue::Unknown)?;
                }
                staging::StagingReplayEvent::EndPayload => {
                    let certificate = current.take().ok_or(staging::StagingIssue::Unknown)?;
                    if certificate.rows != ordinal || certificate.witness_chain != chain {
                        return Err(staging::StagingIssue::Unknown);
                    }
                    digest.update(certificate.certificate_digest());
                    rows = rows
                        .checked_add(ordinal)
                        .ok_or(staging::StagingIssue::Unknown)?;
                    payloads = payloads
                        .checked_add(1)
                        .ok_or(staging::StagingIssue::Unknown)?;
                }
            }
            Ok(())
        })
        .map_err(staging_error)?;
    if current.is_some()
        || payloads != association.payload_count()
        || rows != association.row_count()
        || <[u8; 32]>::from(digest.finalize()) != association.certificate_set_digest()
    {
        return Err(invalid());
    }
    Ok(())
}

/// Minted only after authenticating the completed exact private cohort and
/// observing every recorded payload absent under the unchanged closed source.
pub(crate) struct LegacyStagingCohortDone {
    original: LegacyClosedVersion,
    directory: FixedFileStamp,
}
impl LegacyStagingCohortDone {
    pub(crate) fn original_source(&self) -> &LegacyClosedVersion {
        &self.original
    }
    pub(crate) fn directory_stamp(&self) -> FixedFileStamp {
        self.directory
    }
}

#[allow(clippy::too_many_arguments)]
#[cfg(test)]
mod tests;
