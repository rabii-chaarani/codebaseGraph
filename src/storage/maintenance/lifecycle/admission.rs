//! Bounded mutation admission. Prepared values own advisory facts/buffers only;
//! actual non-Send guards exist solely during a borrowed hot-frame callback.
mod canonical;
mod entry;
mod metadata;
mod scoped;

use entry::{check_entry, check_entry_identity, Entry};

#[cfg(test)]
pub(crate) use metadata::METADATA_WRITE_CUT;
pub(crate) use metadata::{
    prepare_metadata_control, prepare_metadata_recovery, prepare_private_metadata,
    prepare_private_metadata_boxed, with_private_metadata,
    with_reserved_canonical_private_metadata, with_reserved_private_metadata,
    with_reserved_private_metadata_owned_root, PreparedControlUpdate, PreparedPrivateMetadata,
    PrivateMetadataMutation,
};
pub(crate) use scoped::{
    prepare_scoped_invalidation, with_scoped_reference_invalidation,
    with_scoped_reference_invalidation_owned_root, PreparedScopedInvalidation,
};
mod confirmation;
mod target;

pub(crate) use target::{
    observe_maintenance_binding, prepare_target_binding, PreparedTargetBinding,
};

pub(in crate::storage) use confirmation::legacy_confirmation_version_from_records;
pub(crate) use confirmation::{
    capture_legacy_confirmation_source, prepare_legacy_confirmation_source,
    LegacyConfirmationSource, PreparedLegacyConfirmationSource,
};

pub(crate) use canonical::{prepare_canonical, with_prepared_canonical};

use crate::storage::inventory::MaintenanceTarget;
use std::path::{Path, PathBuf};
use {
    crate::storage::layout::direct::DirectLayout, crate::storage::layout::managed::ManagedLayout,
};
use {
    crate::storage::locks::open_fixed_control, crate::storage::locks::FixedControlError,
    crate::storage::locks::FixedControlKind as Kind,
    crate::storage::locks::FixedControlProblem as Problem,
    crate::storage::locks::FixedControlScratch, crate::storage::locks::FixedFileStamp,
    crate::storage::locks::FixedLockedFile, crate::storage::locks::LockMode,
    crate::storage::locks::RootedDirectory,
};
use {
    crate::storage::maintenance::collection::budget::CleanupMemory,
    crate::storage::maintenance::collection::budget::MemoryBox,
    crate::storage::maintenance::collection::budget::MemoryReservation,
    crate::storage::maintenance::collection::budget::MutationGrant,
    crate::storage::maintenance::collection::budget::ReservedBytes,
};
use {
    crate::storage::maintenance::inspection::projection::project_binding,
    crate::storage::maintenance::inspection::projection::BoundConfiguration,
    crate::storage::maintenance::inspection::projection::ProjectionFailure,
};
use {
    crate::storage::maintenance::lifecycle::ownership,
    crate::storage::maintenance::lifecycle::ownership::CanonicalEpochAdvance,
    crate::storage::maintenance::lifecycle::ownership::EpochLock,
    crate::storage::maintenance::lifecycle::ownership::PreparedEpoch,
    crate::storage::maintenance::lifecycle::ownership::ReferenceDomain,
    crate::storage::maintenance::lifecycle::ownership::ReferenceEpoch,
};

pub(crate) type AdmissionError = FixedControlError;
pub(crate) type EpochAdvance = CanonicalEpochAdvance;
fn invalid(problem: Problem) -> AdmissionError {
    AdmissionError::Invalid(problem)
}
fn projection(error: ProjectionFailure) -> AdmissionError {
    match error {
        ProjectionFailure::Resource(error) => AdmissionError::Resource(error),
        _ => invalid(Problem::InvalidRecord),
    }
}
/// OWNED and movable preparation. No self references or storage authority.
pub(crate) struct PreparedCanonical {
    epoch: PreparedEpoch,
    binding: BoundConfiguration,
    repository: Entry,
    state: Entry,
    locks: [Option<Entry>; 10],
    selector_index: usize,
    root: Entry,
    destination: Entry,
    publisher_binding: Entry,
    origin: RootOriginBinding,
    workers: Entry,
    phases: Entry,
    worker_state: Entry,
    direct: bool,
    read: ReservedBytes,
    scratch: FixedControlScratch,
    directory_scratch: [u8; 4096],
    _floor: MemoryReservation,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct RootOriginBinding {
    pub(crate) root: crate::storage::locks::FileIdentity,
    pub(crate) coordination: crate::storage::locks::FileIdentity,
    pub(crate) incarnation: [u8; 32],
    pub(crate) cohort: crate::storage::locks::FileIdentity,
    pub(crate) publication_binding: crate::storage::locks::FileIdentity,
}
pub(crate) struct CanonicalMutation<'a> {
    directory: &'a RootedDirectory,
    root_use: &'a FixedLockedFile,
    selector: &'a FixedLockedFile,
    origin: RootOriginBinding,
    advance: EpochAdvance,
    _same_thread: std::marker::PhantomData<std::rc::Rc<()>>,
}
#[cfg(test)]
pub(crate) mod tests;
