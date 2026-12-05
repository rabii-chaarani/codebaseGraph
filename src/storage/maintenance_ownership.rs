//! Ownership capabilities for maintenance. Inventory observations are never
//! capabilities; every capability below retains the actual OS locks.
use super::atomic::write_json_atomically;
use super::layout::{direct::DirectLayout, managed::ManagedLayout};
use super::locks::{open_locked, path_identity, FileIdentity, LockMode, LockedFile, WriterLease};
use crate::error::NativeError;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

// This record is invalidation evidence, never deletion authority. Every read
// and write has a fixed byte bound; no JSON manifest/configuration is read here.
const REFERENCE_EPOCH_SIZE: usize = 2048;
const REFERENCE_EPOCH_MAGIC: &[u8; 8] = b"CGRFE001";
const REFERENCE_EPOCH_FILE: &str = ".reference-epoch";
const REFERENCE_ACTIVITY_FILE: &str = ".reference-activity.lock";
const REFERENCE_SERIAL_FILE: &str = ".reference-epoch.lock";

mod artifact_use;
pub(crate) use artifact_use::ArtifactUseLease;

#[cfg(test)]
#[path = "maintenance_ownership/tests/artifact_use.rs"]
mod artifact_use_tests;

mod canonical_epoch;
mod database_use;
pub(super) use database_use::paths::database_lock_path;
pub(crate) use database_use::DatabaseUseLease;

#[cfg(test)]
#[path = "maintenance_ownership/tests/database_use.rs"]
mod database_use_tests;
#[cfg(test)]
use database_use_tests::DatabaseUseProof;
mod prepared_epoch;
mod workspace_birth;
pub(super) use workspace_birth::FreshWorkspacePublisher;
mod reference_activity;
mod reference_domain;
#[cfg(test)]
use canonical_epoch::prepare::prepare_canonical_epoch_frame;
pub(crate) use canonical_epoch::CanonicalEpochAdvance;
#[cfg(test)]
use canonical_epoch::CanonicalEpochPaths;
pub(super) use canonical_epoch::{with_canonical_epoch_handles, EpochLock};
pub(crate) use prepared_epoch::advisory::expected_reference_current;
pub(super) use prepared_epoch::PreparedEpoch;
use reference_activity::ReferenceActivity;
mod reference_mutation;
pub(crate) use reference_mutation::{ArtifactRootProducerCapability, ReferenceMutation};

mod reference_epoch;

pub(crate) use reference_domain::ReferenceDomain;
use reference_domain::ReferenceScopeRecord;
pub(crate) use reference_epoch::observe_reference_epoch;
use reference_epoch::{encode_reference_epoch, epoch_root_matches, read_reference_epoch};

impl ReferenceDomain {
    pub(crate) fn for_managed_root(root: &Path) -> Result<Self, NativeError> {
        Self::managed(&ManagedLayout::new(root))
    }

    pub(crate) fn for_direct_paths(database: &Path, manifest: &Path) -> Result<Self, NativeError> {
        Self::direct(&DirectLayout::new(database, manifest))
    }

    pub(crate) fn managed(layout: &ManagedLayout) -> Result<Self, NativeError> {
        Self::observe(
            layout.artifacts_root(),
            layout.storage_root().to_owned(),
            layout.writer_lock_path(),
            [Some(layout.generations_root()), Some(layout.runs_root())],
            1,
        )
    }
    pub(crate) fn direct(layout: &DirectLayout) -> Result<Self, NativeError> {
        let mut domain = Self::observe(
            layout.artifact_root_path(),
            layout
                .db_path()
                .parent()
                .ok_or_else(|| invalid("reference_destination_parent_missing"))?
                .to_owned(),
            layout.writer_lock_path(),
            [None, None],
            2,
        )?;
        let addresses = [
            layout.db_path().to_owned(),
            layout.manifest_path().to_owned(),
        ];
        reference_domain::record_direct_address(&mut domain, addresses);
        Ok(domain)
    }
}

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

/// Borrows actual Exclusive root ownership throughout genuine domain creation.
/// Fixed identities are captured before invoking other creation factories; no
/// factory needs to reopen the exclusively locked coordination header.
pub(crate) struct RootCreationAuthority<'a> {
    lease: &'a ArtifactUseLease,
    nonce: [u8; 32],
    cohort: FileIdentity,
    binding: FileIdentity,
}
impl RootCreationAuthority<'_> {
    pub(crate) fn root(&self) -> &Path {
        &self.lease.root
    }
    pub(crate) fn root_identity(&self) -> FileIdentity {
        self.lease.identity
    }
    pub(crate) fn coordination_identity(&self) -> Result<FileIdentity, NativeError> {
        self.lease.lock.identity()
    }
    pub(crate) fn incarnation(&self) -> Result<[u8; 32], NativeError> {
        Ok(self.nonce)
    }
    pub(crate) fn cohort_identity(&self) -> Result<FileIdentity, NativeError> {
        Ok(self.cohort)
    }
    pub(crate) fn publication_binding_identity(&self) -> Result<FileIdentity, NativeError> {
        Ok(self.binding)
    }
}

/// Mutating entry points call this BEFORE any coordinator/worker/state lock
/// can create a missing Managed root. Only actual create_dir success supplies
/// birth authority; observing an existing directory never enrolls it.
pub(crate) fn initialize_fresh_managed_domain(layout: &ManagedLayout) -> Result<bool, NativeError> {
    let Some(fresh) = super::layout::root::create_fresh_reference_root(layout.storage_root())?
    else {
        return Ok(false);
    };
    layout.ensure_roots()?;
    let writer = open_locked(layout.writer_lock_path(), LockMode::Exclusive)?;
    let domain = ReferenceDomain::managed(layout)?;
    // Cleanup controls remain optional for primary creation. Partial files are
    // finite Unknown and are never repaired/adopted on a later entry.
    Ok(initialize_fresh_reference_domain(&domain, &fresh, &writer).unwrap_or(false))
}

/// Exact first mutating Direct boundary. Existing destinations never acquire
/// coverage from a later fresh cache or from observing an empty directory.
pub(crate) fn initialize_fresh_direct_domain(layout: &DirectLayout) -> Result<bool, NativeError> {
    let Some(parent) = layout.db_path().parent() else {
        return Ok(false);
    };
    if layout.manifest_path().parent() != Some(parent) {
        return Ok(false);
    }
    let Some(fresh) = super::layout::root::create_fresh_reference_root(parent)? else {
        return Ok(false);
    };
    ArtifactUseLease::ensure_root(&layout.artifact_root_path())?;
    let writer = open_locked(layout.writer_lock_path(), LockMode::Exclusive)?;
    let domain = ReferenceDomain::direct(layout)?;
    Ok(initialize_fresh_reference_domain(&domain, &fresh, &writer).unwrap_or(false))
}

struct ReferenceBirth<'a> {
    domain: &'a ReferenceDomain,
    fresh: &'a super::layout::root::FreshReferenceRoot,
    writer: &'a WriterLease,
}

/// Seed coverage only at the birth of the selected destination.
pub(crate) fn initialize_fresh_reference_domain(
    domain: &ReferenceDomain,
    fresh: &super::layout::root::FreshReferenceRoot,
    writer: &WriterLease,
) -> Result<bool, NativeError> {
    reference_epoch::initialize(ReferenceBirth {
        domain,
        fresh,
        writer,
    })
}

fn reference_worker_path(domain: &ReferenceDomain) -> PathBuf {
    match &domain.raw_address {
        Some(pair) => DirectLayout::new(&pair[0], &pair[1]).worker_lock_path(),
        None => domain.destination_root.join("worker.lock"),
    }
}

fn optional_resource_identity(path: &Path) -> Result<Option<FileIdentity>, NativeError> {
    match fs::symlink_metadata(path) {
        Ok(_) => {
            reject_file_alias(path)?;
            path_identity(path).map(Some)
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error.into()),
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

/// Creation-only evidence. This type has no public constructor and is minted
/// only by the genuine fresh-root branch while retaining actual Exclusive use.
pub(crate) struct FreshPublicationRoot<'a> {
    anchor: &'a super::locks::RootedDirectory,
    root_use: &'a LockedFile,
    incarnation: [u8; 32],
}
impl FreshPublicationRoot<'_> {
    pub(crate) fn anchor(&self) -> &super::locks::RootedDirectory {
        self.anchor
    }
    pub(crate) fn incarnation(&self) -> [u8; 32] {
        self.incarnation
    }
    pub(crate) fn coordination_identity(&self) -> std::io::Result<FileIdentity> {
        if self.root_use.mode() != LockMode::Exclusive {
            return Err(std::io::ErrorKind::InvalidInput.into());
        }
        self.root_use.identity().map_err(|error| match error {
            NativeError::Io(error) => error,
            _ => std::io::ErrorKind::InvalidInput.into(),
        })
    }
}

fn absolute(path: &Path) -> Result<PathBuf, NativeError> {
    Ok(if path.is_absolute() {
        path.to_owned()
    } else {
        std::env::current_dir()?.join(path)
    })
}
fn directory_identity(path: &Path) -> Result<FileIdentity, NativeError> {
    if !fs::symlink_metadata(path)?.is_dir() {
        return Err(invalid("use_root_not_directory"));
    }
    path_identity(path)
}
fn reject_file_alias(path: &Path) -> Result<(), NativeError> {
    let metadata = match fs::symlink_metadata(path) {
        Ok(m) => m,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(e) => return Err(e.into()),
    };
    if metadata.file_type().is_symlink() || !metadata.is_file() {
        return Err(invalid("resource_symlink_or_not_file"));
    }
    let file = fs::File::open(path)?;
    if super::locks::file_link_count(&file)? != 1
        || super::locks::file_identity(&file)? != path_identity(path)?
    {
        return Err(invalid("resource_hardlink_or_identity_ambiguous"));
    }
    Ok(())
}
fn invalid(reason: impl Into<String>) -> NativeError {
    NativeError::InvalidInput(reason.into())
}

#[derive(Debug, Serialize, Deserialize)]
struct PairRegistration {
    database: PathBuf,
    manifest: PathBuf,
}

/// Stable registration records are evidence of possible overlap, never proof
/// of quiescence. Keep them after a session so an alternate pair cannot vanish
/// from the retirement decision as soon as its current reader exits.
pub(crate) fn register_direct_pair(layout: &DirectLayout) -> Result<(), NativeError> {
    let first = layout.registration_path();
    let second = layout
        .manifest_path()
        .parent()
        .unwrap_or_else(|| Path::new("."))
        .join(
            first
                .file_name()
                .ok_or_else(|| invalid("registration_name_missing"))?,
        );
    let record = PairRegistration {
        database: absolute(layout.db_path())?,
        manifest: absolute(layout.manifest_path())?,
    };
    for path in [first, second] {
        if path.exists() {
            reject_file_alias(&path)?;
            let existing: PairRegistration = serde_json::from_slice(&fs::read(&path)?)?;
            if existing.database != record.database || existing.manifest != record.manifest {
                return Err(invalid("direct_registration_conflict"));
            }
        } else {
            write_json_atomically(&path, &record)?;
        }
    }
    Ok(())
}
#[cfg(test)]
#[path = "maintenance_ownership/tests/reference_adapter.rs"]
mod reference_adapter;

#[cfg(test)]
pub(crate) use reference_adapter::{
    claim_maintenance, observe_artifact_cohort, MaintenanceAdmission,
};

#[cfg(test)]
pub(crate) mod tests;

struct WorkspaceBirth<'a> {
    fresh: &'a super::layout::root::FreshReferenceRoot,
    domain: &'a ReferenceDomain,
    owner: &'a LockedFile,
    kind: u8,
}

/// Register a newly created workspace under a live producer capability.
pub(super) fn initialize_workspace_publisher(
    fresh: &super::layout::root::FreshReferenceRoot,
    domain: &ReferenceDomain,
    mutation: &ReferenceMutation<'_>,
    owner: &LockedFile,
    kind: u8,
) -> Result<Option<FreshWorkspacePublisher>, NativeError> {
    workspace_birth::initialize(
        WorkspaceBirth {
            fresh,
            domain,
            owner,
            kind,
        },
        mutation,
    )
}

impl ReferenceDomain {
    pub(crate) fn workspace_startup_path(&self) -> PathBuf {
        self.destination_root.join(".workspace-startup.lock")
    }
    pub(crate) fn workspace_registry(
        &self,
        kind: u8,
        state_root: Option<&Path>,
    ) -> Option<PathBuf> {
        match (self.scope.kind, kind) {
            (1, 1) => Some(self.destination_root.join("runs")),
            (1, 2) => Some(self.destination_root.join("workers")),
            (1, 3) => Some(self.destination_root.join("phases")),
            (2, 1) => Some(
                state_root
                    .unwrap_or(&self.destination_root)
                    .join("direct-runs"),
            ),
            (2, 2) | (2, 3) => self.raw_address.as_ref().map(|pair| {
                let layout = DirectLayout::new(&pair[0], &pair[1]);
                if kind == 2 {
                    layout.worker_workspace_root_path()
                } else {
                    layout.phase_workspace_root()
                }
            }),
            _ => None,
        }
    }
}

/// Storage-private sealed-by-visibility producer interface. Implementations
/// borrow actual live owner/activity guards; serialized facts cannot implement
/// this at any external producer API boundary.
pub(super) trait PublicationRootAuthority {
    fn root(&self) -> &Path;
    fn root_identity(&self) -> FileIdentity;
    fn coordination_identity(&self) -> FileIdentity;
    fn incarnation(&self) -> [u8; 32];
    fn cohort_identity(&self) -> FileIdentity;
    fn revalidate(&self) -> Result<bool, NativeError>;
}
impl PublicationRootAuthority for ArtifactRootProducerCapability<'_> {
    fn root(&self) -> &Path {
        ArtifactRootProducerCapability::root(self)
    }
    fn root_identity(&self) -> FileIdentity {
        ArtifactRootProducerCapability::root_identity(self)
    }
    fn coordination_identity(&self) -> FileIdentity {
        ArtifactRootProducerCapability::coordination_identity(self)
    }
    fn incarnation(&self) -> [u8; 32] {
        ArtifactRootProducerCapability::incarnation(self)
    }
    fn cohort_identity(&self) -> FileIdentity {
        ArtifactRootProducerCapability::cohort_identity(self)
    }
    fn revalidate(&self) -> Result<bool, NativeError> {
        ArtifactRootProducerCapability::revalidate(self)
    }
}

// Only the actual administrative enrollment kernel implements this sealed
// borrowing interface. Foundations do not depend on orchestration modules.
pub(super) mod administrative_coverage_seal {
    pub trait Sealed {}
}
pub(crate) trait AdministrativeCoverageAuthority:
    administrative_coverage_seal::Sealed
{
    fn directory(&self) -> &super::locks::RootedDirectory;
    fn artifact_directory(&self) -> &super::locks::RootedDirectory;
    fn writer_identity(&self) -> Result<FileIdentity, super::locks::FixedControlError>;
    fn artifact_use_identity(&self) -> Result<FileIdentity, super::locks::FixedControlError>;
    fn proposed_artifact_incarnation(&self) -> [u8; 32];
    fn is_administrative(&self) -> bool;
}
mod legacy_coverage;
pub(crate) use legacy_coverage::{prepare_legacy_coverage, PreparedLegacyCoverage};

mod automatic_direct;
pub(crate) use automatic_direct::{prepare_automatic_direct, PreparedAutomaticDirect};
