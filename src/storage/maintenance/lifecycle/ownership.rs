//! Ownership capabilities for maintenance. Inventory observations are never
//! capabilities; every capability below retains the actual OS locks.
use crate::error::NativeError;
use crate::storage::locks::FileIdentity;
use serde::{Deserialize, Serialize};
#[cfg(test)]
use {
    crate::storage::layout::direct::DirectLayout, crate::storage::layout::managed::ManagedLayout,
};

// This record is invalidation evidence, never deletion authority. Every read
// and write has a fixed byte bound; no JSON manifest/configuration is read here.
const REFERENCE_EPOCH_SIZE: usize = 2048;
const REFERENCE_EPOCH_MAGIC: &[u8; 8] = b"CGRFE001";
const REFERENCE_EPOCH_FILE: &str = ".reference-epoch";
const REFERENCE_ACTIVITY_FILE: &str = ".reference-activity.lock";
const REFERENCE_SERIAL_FILE: &str = ".reference-epoch.lock";

mod artifact_use;
mod birth;
pub(super) mod callbacks;
pub(crate) use artifact_use::ArtifactUseLease;

#[cfg(test)]
#[path = "ownership/tests/artifact_use.rs"]
mod artifact_use_tests;

mod canonical_epoch;
mod database_use;
pub(in crate::storage) use database_use::paths::database_lock_path;
pub(crate) use database_use::DatabaseUseLease;

#[cfg(test)]
#[path = "ownership/tests/database_use.rs"]
mod database_use_tests;
#[cfg(test)]
use database_use_tests::DatabaseUseProof;
mod owned_paths;
mod prepared_epoch;
mod publication_root;
mod reference_activity;
mod reference_domain;
mod registration;
pub(super) use registration::single_registration;
mod workspace_birth;

use owned_paths::{absolute, directory_identity, optional_resource_identity, reject_file_alias};
pub(in crate::storage) use publication_root::PublicationRootAuthority;
pub(crate) use publication_root::{FreshPublicationRoot, RootCreationAuthority};

pub(crate) use birth::initialize_fresh_reference_domain;
use birth::ReferenceBirth;
#[cfg(test)]
use canonical_epoch::prepare::prepare_canonical_epoch_frame;
pub(crate) use canonical_epoch::CanonicalEpochAdvance;
#[cfg(test)]
use canonical_epoch::CanonicalEpochPaths;
pub(in crate::storage) use canonical_epoch::{with_canonical_epoch_handles, EpochLock};
pub(crate) use prepared_epoch::advisory::expected_reference_current;
pub(in crate::storage) use prepared_epoch::PreparedEpoch;
use reference_activity::ReferenceActivity;
use reference_domain::workspace::reference_worker_path;
pub(in crate::storage) use workspace_birth::entry::initialize_workspace_publisher;
pub(in crate::storage) use workspace_birth::FreshWorkspacePublisher;

mod layout_entry;
pub(crate) use layout_entry::{
    initialize_fresh_direct_domain, initialize_fresh_managed_domain, register_direct_pair,
};
#[cfg(test)]
use registration::PairRegistration;
mod reference_mutation;
pub(crate) use reference_mutation::{ArtifactRootProducerCapability, ReferenceMutation};

mod reference_epoch;

pub(crate) use reference_domain::ReferenceDomain;
use reference_domain::ReferenceScopeRecord;
pub(crate) use reference_epoch::observe_reference_epoch;
use reference_epoch::{encode_reference_epoch, epoch_root_matches, read_reference_epoch};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
struct ReferenceEpochRecord {
    version: u32,
    root: FileIdentity,
    use_lock: FileIdentity,
    use_incarnation: [u8; 32],
    cohort: FileIdentity,
    scope: ReferenceScopeRecord,
    incarnation: [u8; 32],
    activity: FileIdentity,
    serial: FileIdentity,
    counter: u64,
    covered: bool,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ReferenceEpoch {
    file: FileIdentity,
    record: ReferenceEpochRecord,
}
impl ReferenceEpoch {
    pub(crate) fn counter(&self) -> u64 {
        self.record.counter
    }
}
#[derive(Debug)]
// Fixed inline protocol/lease state: boxing would add a separately accounted allocation.
#[allow(clippy::large_enum_variant)]
pub(crate) enum EpochObservation {
    Verified(ReferenceEpoch),
    Pending(PendingEpochReason),
}

#[cfg(test)]
type PendingEpochReason = String;
#[cfg(not(test))]
type PendingEpochReason = ();
fn pending_epoch(_reason: &str) -> EpochObservation {
    #[cfg(test)]
    {
        EpochObservation::Pending(_reason.into())
    }
    #[cfg(not(test))]
    {
        EpochObservation::Pending(())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
enum CohortOrigin {
    GuardedCreation,
    ControlledMigration,
}

/// Exact physical root and stable lock identity, produced only under upgraded
/// producer ownership or explicit operator-controlled migration. No PID/time
/// or mere record presence supplies proof.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct ArtifactCohortRecord {
    version: u32,
    root: FileIdentity,
    coordination: FileIdentity,
    coordination_incarnation: [u8; 32],
    origin: CohortOrigin,
}

fn invalid(reason: impl Into<String>) -> NativeError {
    NativeError::InvalidInput(reason.into())
}

#[cfg(test)]
#[path = "ownership/tests/reference_adapter.rs"]
mod reference_adapter;

#[cfg(test)]
pub(crate) use reference_adapter::{
    claim_maintenance, observe_artifact_cohort, MaintenanceAdmission,
};

#[cfg(test)]
pub(crate) mod tests;

// Only the actual administrative enrollment kernel implements this sealed
// borrowing interface. Foundations do not depend on orchestration modules.
pub(in crate::storage) mod administrative_coverage_seal {
    pub trait Sealed {}
}
pub(crate) trait AdministrativeCoverageAuthority:
    administrative_coverage_seal::Sealed
{
    fn directory(&self) -> &crate::storage::locks::RootedDirectory;
    fn artifact_directory(&self) -> &crate::storage::locks::RootedDirectory;
    fn writer_identity(&self) -> Result<FileIdentity, crate::storage::locks::FixedControlError>;
    fn artifact_use_identity(
        &self,
    ) -> Result<FileIdentity, crate::storage::locks::FixedControlError>;
    fn proposed_artifact_incarnation(&self) -> [u8; 32];
    fn is_administrative(&self) -> bool;
}
mod legacy_coverage;
pub(crate) use legacy_coverage::{prepare_legacy_coverage, PreparedLegacyCoverage};

mod automatic_direct;
pub(crate) use automatic_direct::{prepare_automatic_direct, PreparedAutomaticDirect};
