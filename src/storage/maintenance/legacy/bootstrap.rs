//! Legacy source enrollment, recovery, and scope mutation.

use crate::storage::locks::FixedControlError;
use crate::storage::maintenance::lifecycle::controls::CommitFact;
use std::fs::File;
use std::path::{Path, PathBuf};
use {crate::storage::inventory::DirectPair, crate::storage::inventory::MaintenanceTarget};
use {
    crate::storage::locks::FileIdentity, crate::storage::locks::FixedControlScratch,
    crate::storage::locks::FixedFileStamp, crate::storage::locks::FixedLockedFile,
    crate::storage::locks::COORDINATION_HEADER_BYTES,
};
use {
    crate::storage::maintenance::collection::budget::CleanupMemory,
    crate::storage::maintenance::collection::budget::MemoryBox,
    crate::storage::maintenance::collection::budget::MemoryReservation,
};
use {
    crate::storage::maintenance::legacy::guard::Binding,
    crate::storage::maintenance::legacy::guard::PreparedSourcePublication,
    crate::storage::maintenance::legacy::guard::Record,
};
use {
    crate::storage::maintenance::lifecycle::admission::LegacyConfirmationSource,
    crate::storage::maintenance::lifecycle::admission::PreparedTargetBinding,
};

mod closed_effect;
mod cohort;
mod cohort_scope;
mod completion;
mod coordination;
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
mod transition;

pub(crate) use closed_effect::{with_closed_source, with_closed_staging_source};
pub(crate) use cohort::{observe_accepted_root_cohort_boxed, AcceptedLegacyRootCohort};
use cohort_scope::digest as legacy_cohort_scope;
pub(crate) use completion::{publish::finish_legacy_retirement, with_legacy_root_completion};
use coordination::{
    existing_coordination_nonce, init_coordination, init_owner_coordination, raw_coordination,
};
pub(crate) use enrollment::authority::LegacyEnrollmentAuthority;
pub(crate) use enrollment::entrypoints::{
    with_legacy_enrollment, with_legacy_enrollment_automatic, with_legacy_enrollment_in_cohort,
};
use entry::{checked::checked_entry, locked::lock_entry, Entry};
use source_birth::PreparedSourceBirth;
use source_observation::PreparedSourceObservation;
pub(crate) use source_observation::{
    observe_legacy_member_name, observe_legacy_source_version,
    observe_legacy_staging_source_version, LegacyClosedVersion,
};
pub(crate) use source_owner::{reopen_legacy_source_owner, reopen_legacy_staging_owner};
pub(crate) use source_preparation::scope::prepare_legacy_scope;
#[cfg(test)]
pub(crate) use staging_enrollment::with_legacy_staging_enrollment;
pub(crate) use staging_enrollment::{
    with_legacy_staging_enrollment_in_cohort, LegacyStagingEnrollmentAuthority,
};
pub(crate) use staging_scope::prepare_legacy_staging_scope_boxed;
#[cfg(test)]
pub(crate) use transition::abort_legacy_staging_preparation;
pub(crate) use transition::{
    begin_legacy_retirement, begin_legacy_staging_retirement, finish_legacy_staging_cohort,
    reopen_completed_legacy_staging,
};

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
    coordination: [[u8; COORDINATION_HEADER_BYTES]; 3],
    enrollment_waiting: bool,
    birth: Option<MemoryBox<PreparedSourceBirth>>,
    observation: Option<MemoryBox<PreparedSourceObservation>>,
    publication: Option<MemoryBox<PreparedSourcePublication>>,
    freeze_cache: bool,
    confirmation_source: Option<LegacyConfirmationSource>,
    captured: scope_layout::captures::Captured,
    _floor: MemoryReservation,
}

pub(crate) struct LegacySourceOwner {
    state_stamp: FixedFileStamp,
    state_pin: File,
    gate_pin: File,
    gate_header: [u8; COORDINATION_HEADER_BYTES],
    artifact_header: [u8; COORDINATION_HEADER_BYTES],
    owner_header: [u8; COORDINATION_HEADER_BYTES],
    commit: CommitFact,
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
    binding: MemoryBox<PreparedTargetBinding>,
    nonce: [u8; 32],
    owner_nonce: [u8; 32],
    coordination: [[u8; COORDINATION_HEADER_BYTES]; 3],
    enrollment_waiting: bool,
    birth: Option<MemoryBox<PreparedSourceBirth>>,
    observation: Option<MemoryBox<PreparedSourceObservation>>,
    publication: Option<MemoryBox<PreparedSourcePublication>>,
    job: [u8; 32],
    scratch: MemoryBox<FixedControlScratch>,
    _floor: MemoryReservation,
}

// Preserve the existing value API for standalone callers; worker preparation
// returns the charged opaque cohort directly without copying its raw Result.
#[allow(dead_code)]
pub(crate) fn observe_accepted_root_cohort(
    target: &MaintenanceTarget,
    binding: &PreparedTargetBinding,
    memory: &CleanupMemory,
) -> Result<Option<AcceptedLegacyRootCohort>, FixedControlError> {
    observe_accepted_root_cohort_boxed(target, binding, memory)
        .map(|cohort| cohort.map(MemoryBox::into_inner))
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
        .map(MemoryBox::into_inner)
}

#[cfg(test)]
mod tests;

#[cfg(test)]
#[path = "bootstrap/tests/source_recovery_tests.rs"]
mod source_recovery_tests;

#[cfg(test)]
#[path = "bootstrap/tests/cohort_preparation_layout_tests.rs"]
mod cohort_preparation_layout_tests;

#[cfg(test)]
#[path = "bootstrap/tests/retained_source_observation_layout_tests.rs"]
mod retained_source_observation_layout_tests;

#[cfg(test)]
#[path = "bootstrap/tests/staging_scope_layout_tests.rs"]
mod staging_scope_layout_tests;
