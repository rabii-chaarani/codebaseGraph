//! Ownership capabilities for maintenance. Inventory observations are never
//! capabilities; every capability below retains the actual OS locks.
use super::atomic::write_json_atomically;
#[cfg(test)]
use super::inventory::real_path;
use super::layout::{direct::DirectLayout, managed::ManagedLayout};
use super::locks::{
    open_locked, open_shared_coordination, path_identity, try_open_locked_in_existing_parent,
    FileIdentity, LockMode, LockedFile, WriterLease,
};
use super::maintenance_generation_gate::startup::before_native_open;
use super::maintenance_generation_gate::startup::recheck_before_native;
use crate::error::NativeError;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

// This record is invalidation evidence, never deletion authority. Every read
// and write has a fixed byte bound; no JSON manifest/configuration is read here.
const REFERENCE_EPOCH_SIZE: usize = 2048;
const REFERENCE_EPOCH_MAGIC: &[u8; 8] = b"CGRFE001";
const REFERENCE_EPOCH_FILE: &str = ".reference-epoch";
const REFERENCE_ACTIVITY_FILE: &str = ".reference-activity.lock";
const REFERENCE_SERIAL_FILE: &str = ".reference-epoch.lock";

mod canonical_epoch;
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

#[derive(Debug)]
pub(crate) struct ArtifactUseLease {
    root: PathBuf,
    identity: FileIdentity,
    lock: LockedFile,
    reference_activity: Option<ReferenceActivity>,
    legacy_source: Option<super::maintenance_legacy_guard::LegacySourceUseGuard>,
}
impl ArtifactUseLease {
    pub(crate) fn ensure_root(root: &Path) -> Result<(), NativeError> {
        let root = absolute(root)?;
        fs::create_dir_all(
            root.parent()
                .ok_or_else(|| invalid("artifact_parent_missing"))?,
        )?;
        match fs::create_dir(&root) {
            Ok(()) => {
                let identity = directory_identity(&root)?;
                if let Some(lock) =
                    try_open_locked_in_existing_parent(root.join(".use.lock"), LockMode::Exclusive)?
                {
                    let lease = Self {
                        root,
                        identity,
                        lock,
                        reference_activity: None,
                        legacy_source: None,
                    };
                    lease.write_guarded_creation_record()?;
                }
            }
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {
                directory_identity(&root)?;
            }
            Err(error) => return Err(error.into()),
        }
        Ok(())
    }

    fn write_guarded_creation_record(&self) -> Result<(), NativeError> {
        let mut incarnation = [0; 32];
        getrandom::fill(&mut incarnation)
            .map_err(|_| invalid("artifact_coordination_entropy_unavailable"))?;
        self.revalidate()?;
        // Failure to prepare optional provenance cannot introduce a new primary
        // write requirement. No header/cohort is published if anchoring fails.
        let anchor = match super::locks::RootedDirectory::open(&self.root, self.identity) {
            Ok(anchor) => anchor,
            Err(_) => return Ok(()),
        };
        let named_use = anchor.open_existing(b".use.lock")?;
        if super::locks::file_identity(&named_use)? != self.lock.identity()? {
            return Err(invalid("artifact_coordination_incarnation_changed"));
        }
        drop(named_use);
        self.lock.initialize_creation_incarnation(incarnation)?;
        {
            let fresh = FreshPublicationRoot {
                anchor: &anchor,
                root_use: &self.lock,
                incarnation,
            };
            let mut scratch = super::maintenance_controls::PublicationFactoryScratch::new();
            // Partial controls remain finite Unknown. Primary publication must
            // use S3's approved safe lanes without inventing origin attestation.
            let _ =
                super::maintenance_controls::initialize_publication_controls(&fresh, &mut scratch);
        }
        let record = self.record(CohortOrigin::GuardedCreation)?;
        let mut file = anchor.create_new(b".use-cohort.json")?;
        serde_json::to_writer(&mut file, &record)?;
        file.sync_all()?;
        #[cfg(not(windows))]
        anchor.sync_namespace()?;
        #[cfg(windows)]
        {
            // The existing primary cohort policy never fails an otherwise
            // successful write for unsupported Windows directory flushing.
            // Publisher attestation independently requires both actual flushes.
            let _ = anchor.sync_namespace();
        }
        self.revalidate()?;
        Ok(())
    }

    pub(crate) fn acquire_shared(root: &Path) -> Result<Self, NativeError> {
        let root = absolute(root)?;
        let parent = root
            .parent()
            .ok_or_else(|| invalid("artifact_parent_missing"))?;
        fs::create_dir_all(parent)?;
        let created = match fs::create_dir(&root) {
            Ok(()) => true,
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => false,
            Err(e) => return Err(e.into()),
        };
        let identity = directory_identity(&root)?;
        if fs::symlink_metadata(root.join(REFERENCE_EPOCH_FILE)).is_ok()
            && fs::symlink_metadata(root.join(".use.lock")).is_err()
        {
            return Err(invalid("reference_use_lock_missing"));
        }
        let lock = open_locked(
            root.join(".use.lock"),
            if created {
                LockMode::Exclusive
            } else {
                LockMode::Shared
            },
        )?;
        let mut lease = Self {
            root,
            identity,
            lock,
            reference_activity: None,
            legacy_source: None,
        };
        lease.revalidate()?;
        // Only the process that created this incarnation can establish guarded
        // creation. Existing unproven roots remain legacy until explicit S3
        // confirmation. A create_new write cannot replace an existing proof.
        if created {
            lease.write_guarded_creation_record()?;
            let incarnation = lease.lock.coordination_incarnation()?;
            lease.lock = lease.lock.share_after_creation()?;
            lease.revalidate()?;
            // Check the actual held header after any Windows downgrade gap.
            if lease.lock.coordination_incarnation()? != incarnation {
                return Err(invalid("artifact_coordination_incarnation_changed"));
            }
        }
        lease.legacy_source =
            super::maintenance_legacy_guard::before_artifact_producer(&lease.root)?;
        lease.reference_activity = ReferenceActivity::begin(&lease.root, None, false, &lease.lock)?;
        Ok(lease)
    }

    pub(crate) fn bind_reference_domain(
        &mut self,
        domain: &ReferenceDomain,
    ) -> Result<(), NativeError> {
        self.revalidate()?;
        if domain.artifact_identity != Some(self.identity) {
            return Err(invalid("reference_artifact_domain_mismatch"));
        }
        self.reference_activity =
            ReferenceActivity::begin(&self.root, Some(domain), false, &self.lock)?;
        Ok(())
    }
    pub(crate) fn acquire_in_domain(domain: &ReferenceDomain) -> Result<Self, NativeError> {
        let mut lease = Self::acquire_shared(&domain.artifact_root)?;
        lease.bind_reference_domain(domain)?;
        Ok(lease)
    }

    /// Cache-consumer guard: existing-only readonly Shared ownership, with no
    /// creation, reference epoch increment, optional cohort decode or repair.
    /// Mere use never establishes collection ownership for a caller-owned root.
    pub(crate) fn try_existing_shared_read(root: &Path) -> Result<Option<Self>, NativeError> {
        let root = absolute(root)?;
        let identity = match directory_identity(&root) {
            Ok(identity) => identity,
            Err(NativeError::Io(error)) if error.kind() == std::io::ErrorKind::NotFound => {
                return Ok(None)
            }
            Err(error) => return Err(error),
        };
        let lock =
            match super::locks::try_open_existing_shared_coordination(&root.join(".use.lock")) {
                Ok(Some(lock)) => lock,
                Ok(None) => return Ok(None),
                Err(NativeError::Io(error)) if error.kind() == std::io::ErrorKind::NotFound => {
                    return Ok(None)
                }
                Err(error) => return Err(error),
            };
        let lease = Self {
            root,
            identity,
            lock,
            reference_activity: None,
            legacy_source: None,
        };
        lease.revalidate()?;
        Ok(Some(lease))
    }

    pub(crate) fn try_exclusive(root: &Path) -> Result<Option<Self>, NativeError> {
        let root = absolute(root)?;
        let identity = directory_identity(&root)?;
        let Some(lock) =
            try_open_locked_in_existing_parent(root.join(".use.lock"), LockMode::Exclusive)?
        else {
            return Ok(None);
        };
        let lease = Self {
            root,
            identity,
            lock,
            reference_activity: None,
            legacy_source: None,
        };
        lease.revalidate()?;
        Ok(Some(lease))
    }

    fn revalidate(&self) -> Result<(), NativeError> {
        if directory_identity(&self.root)? != self.identity
            || !self
                .lock
                .verifies(&self.root.join(".use.lock"), self.lock_mode())?
        {
            return Err(invalid("artifact_root_incarnation_changed"));
        }
        Ok(())
    }
    fn lock_mode(&self) -> LockMode {
        self.lock.mode()
    }
    fn record(&self, origin: CohortOrigin) -> Result<ArtifactCohortRecord, NativeError> {
        self.revalidate()?;
        Ok(ArtifactCohortRecord {
            version: 2,
            root: self.identity,
            coordination: self.lock.identity()?,
            coordination_incarnation: self
                .lock
                .coordination_incarnation()?
                .ok_or_else(|| invalid("artifact_coordination_incarnation_unknown"))?,
            origin,
        })
    }
    #[cfg(test)]
    fn cohort_verified(&self) -> Result<bool, NativeError> {
        self.revalidate()?;
        let path = self.root.join(".use-cohort.json");
        if !real_path(&path) {
            return Ok(false);
        }
        reject_file_alias(&path)?;
        let identity = path_identity(&path)?;
        let file = fs::File::open(&path)?;
        if super::locks::file_identity(&file)? != identity {
            return Ok(false);
        }
        let record: ArtifactCohortRecord = match serde_json::from_reader(&file) {
            Ok(record) => record,
            Err(_) => return Ok(false),
        };
        Ok(path_identity(&path)? == identity
            && record.version == 2
            && record.root == self.identity
            && record.coordination == self.lock.identity()?
            && self.lock.coordination_incarnation()? == Some(record.coordination_incarnation))
    }
    pub(crate) fn into_lock(self) -> LockedFile {
        let mut lock = self.lock;
        if let Some(activity) = self.reference_activity {
            if let Some(guard) = activity.guard {
                lock.retain(guard);
            }
        }
        lock
    }
}

/// Physical-parent family ownership covers all equivalent filename spellings,
/// including absent-to-created resources. Basename guards remain secondary;
/// filesystem case folding/normalization is never emulated as authority. Raw
/// Direct pair-derived writer/journal keys stay unchanged.
#[derive(Debug)]
pub(crate) struct DatabaseUseLease {
    resource: PathBuf,
    parent: PathBuf,
    parent_identity: FileIdentity,
    family: Arc<LockedFile>,
    lock: Arc<LockedFile>,
    parent_pin: fs::File,
    legacy_source: Option<super::maintenance_legacy_guard::LegacyNativeUseGuard>,
}
impl DatabaseUseLease {
    pub(crate) fn acquire_shared(database: &Path) -> Result<Self, NativeError> {
        let startup = before_native_open(database)?;
        let legacy_source = super::maintenance_legacy_guard::before_native_open(database)?;
        let (parent, path) = database_lock_path(database, true)?;
        let parent_identity = directory_identity(&parent)?;
        let parent_pin =
            super::locks::RootedDirectory::open_readonly_root(&parent, parent_identity)?
                .pin_handle()?;
        let family = Arc::new(open_shared_coordination(
            &parent.join(".database-use-family.lock"),
        )?);
        let lock = Arc::new(open_shared_coordination(&path)?);
        let lease = Self {
            resource: absolute(database)?,
            parent,
            parent_identity,
            family,
            lock,
            parent_pin,
            legacy_source,
        };
        lease.revalidate()?;
        recheck_before_native(startup.as_ref(), database)?;
        super::maintenance_legacy_guard::recheck_before_native(
            lease.legacy_source.as_ref(),
            database,
        )?;
        drop(startup);
        Ok(lease)
    }

    #[cfg(test)]
    pub(crate) fn try_exclusive(database: &Path) -> Result<Option<Self>, NativeError> {
        Ok(Self::try_exclusive_many(&[database])?.and_then(|mut leases| leases.pop()))
    }

    /// One acquisition group owns each physical parent and each basename guard
    /// once. This is explicit group authority, never process-wide reentrancy.
    /// All guards remain live until the final group member using them drops.
    #[cfg(test)]
    pub(crate) fn try_exclusive_many(
        databases: &[&Path],
    ) -> Result<Option<Vec<Self>>, NativeError> {
        let mut families: Vec<(FileIdentity, Arc<LockedFile>)> = Vec::new();
        let mut resource_locks: Vec<(FileIdentity, PathBuf, Arc<LockedFile>)> = Vec::new();
        let mut leases = Vec::new();
        for database in databases {
            let (parent, path) = database_lock_path(database, false)?;
            let parent_identity = directory_identity(&parent)?;
            let parent_pin =
                super::locks::RootedDirectory::open_readonly_root(&parent, parent_identity)?
                    .pin_handle()?;
            let family = if let Some((_, guard)) = families
                .iter()
                .find(|(identity, _)| *identity == parent_identity)
            {
                Arc::clone(guard)
            } else {
                let Some(guard) = try_open_locked_in_existing_parent(
                    parent.join(".database-use-family.lock"),
                    LockMode::Exclusive,
                )?
                else {
                    return Ok(None);
                };
                let guard = Arc::new(guard);
                families.push((parent_identity, Arc::clone(&guard)));
                guard
            };
            let name = path
                .file_name()
                .ok_or_else(|| invalid("database_coordination_name_missing"))?
                .to_owned();
            let lock = if let Some((_, _, guard)) = resource_locks
                .iter()
                .find(|(identity, key, _)| *identity == parent_identity && key.as_os_str() == name)
            {
                Arc::clone(guard)
            } else {
                let Some(guard) = try_open_locked_in_existing_parent(&path, LockMode::Exclusive)?
                else {
                    return Ok(None);
                };
                let guard = Arc::new(guard);
                resource_locks.push((parent_identity, PathBuf::from(name), Arc::clone(&guard)));
                guard
            };
            let lease = Self {
                resource: absolute(database)?,
                parent,
                parent_identity,
                family,
                lock,
                parent_pin,
                legacy_source: None,
            };
            lease.revalidate()?;
            leases.push(lease);
        }
        Ok(Some(leases))
    }

    fn revalidate(&self) -> Result<(), NativeError> {
        let addressed_parent = fs::canonicalize(
            self.resource
                .parent()
                .ok_or_else(|| invalid("database_parent_missing"))?,
        )?;
        if super::locks::file_identity(&self.parent_pin)? != self.parent_identity
            || directory_identity(&self.parent)? != self.parent_identity
            || directory_identity(&addressed_parent)? != self.parent_identity
            || !self.family.is_current()?
            || !self.lock.is_current()?
        {
            return Err(invalid("database_parent_incarnation_changed"));
        }
        Ok(())
    }

    /// Identity evidence, never a transferable deletion capability. S3 retains
    /// this exclusive lease while validating/detaching the corresponding file.
    #[cfg(test)]
    pub(crate) fn exclusive_proof(&self) -> Result<DatabaseUseProof, NativeError> {
        self.revalidate()?;
        if self.family.mode() != LockMode::Exclusive || self.lock.mode() != LockMode::Exclusive {
            return Err(invalid("database_use_not_exclusive"));
        }
        Ok(DatabaseUseProof {
            resource: self.resource.clone(),
            file: optional_resource_identity(&self.resource)?,
            parent: self.parent_identity,
            family_coordination_path: self.family.path().to_owned(),
            family_coordination: self.family.identity()?,
            coordination_path: self.lock.path().to_owned(),
            coordination: self.lock.identity()?,
        })
    }

    /// Producer conversion retains BOTH guards through the enclosing Direct
    /// session. A member of a shared exclusive group cannot be extracted alone.
    pub(crate) fn into_lock(self) -> Result<LockedFile, NativeError> {
        let mut lock =
            Arc::try_unwrap(self.lock).map_err(|_| invalid("database_use_group_still_shared"))?;
        let family =
            Arc::try_unwrap(self.family).map_err(|_| invalid("database_use_group_still_shared"))?;
        lock.retain(family);
        Ok(lock)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[cfg(test)]
pub(crate) struct DatabaseUseProof {
    resource: PathBuf,
    file: Option<FileIdentity>,
    parent: FileIdentity,
    family_coordination_path: PathBuf,
    family_coordination: FileIdentity,
    coordination_path: PathBuf,
    coordination: FileIdentity,
}

pub(super) fn database_lock_path(
    database: &Path,
    create_parent: bool,
) -> Result<(PathBuf, PathBuf), NativeError> {
    let database = absolute(database)?;
    reject_file_alias(&database)?;
    let parent = database
        .parent()
        .ok_or_else(|| invalid("database_parent_missing"))?;
    if create_parent {
        fs::create_dir_all(parent)?;
    }
    let parent = fs::canonicalize(parent)?;
    let basename = database
        .file_name()
        .ok_or_else(|| invalid("database_name_missing"))?
        .to_str()
        .ok_or_else(|| invalid("database_name_not_utf8"))?
        .to_lowercase();
    let hash = format!("{:x}", Sha256::digest(basename.as_bytes()));
    let lock = parent.join(format!(".database-use-{hash}.lock"));
    Ok((parent, lock))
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
