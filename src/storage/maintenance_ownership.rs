//! Ownership capabilities for maintenance. Inventory observations are never
//! capabilities; every capability below retains the actual OS locks.
use super::atomic::write_json_atomically;
#[cfg(test)]
use super::containment::{probe_descriptor, BuildDescriptorV2};
use super::inventory::real_path;
#[cfg(test)]
use super::inventory::{bound_roles_overlap, default_direct, observe_binding, ObservedBinding};
#[cfg(test)]
use super::inventory::{same_physical_path, DirectPair, MaintenanceTarget};
use super::layout::{direct::DirectLayout, managed::ManagedLayout};
use super::locks::{
    open_locked, open_shared_coordination, path_identity, try_open_existing_locked,
    try_open_locked_in_existing_parent, FileIdentity, LockMode, LockedFile, WriterLease,
};
use super::maintenance_generation_gate::startup::before_native_open;
use super::maintenance_generation_gate::startup::recheck_before_native;
use crate::error::NativeError;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::fs::{self, OpenOptions};
use std::io::{Read, Seek, SeekFrom, Write};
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
mod reference_domain;
#[cfg(test)]
use canonical_epoch::prepare::prepare_canonical_epoch_frame;
pub(crate) use canonical_epoch::CanonicalEpochAdvance;
#[cfg(test)]
use canonical_epoch::CanonicalEpochPaths;
pub(super) use canonical_epoch::{with_canonical_epoch_handles, EpochLock};
pub(crate) use prepared_epoch::advisory::expected_reference_current;
pub(super) use prepared_epoch::PreparedEpoch;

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

#[derive(Debug)]
struct ReferenceActivity {
    guard: Option<LockedFile>,
    #[cfg(test)]
    reason: Option<String>,
    producer_binding: Option<ArtifactRootProducerBinding>,
}

#[derive(Debug, Clone, Copy)]
struct ArtifactRootProducerBinding {
    root: FileIdentity,
    coordination: FileIdentity,
    incarnation: [u8; 32],
    cohort: FileIdentity,
}
impl ReferenceActivity {
    fn untracked(_reason: &str) -> Self {
        Self {
            guard: None,
            #[cfg(test)]
            reason: Some(_reason.into()),
            producer_binding: None,
        }
    }
    fn begin(
        root: &Path,
        expected: Option<&ReferenceDomain>,
        nonblocking: bool,
        held_root_use: &LockedFile,
    ) -> Result<Option<Self>, NativeError> {
        // Never create missing epoch/control proof or silently revive coverage.
        match fs::symlink_metadata(root.join(REFERENCE_EPOCH_FILE)) {
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                return Ok(Some(Self::untracked("reference_epoch_missing")))
            }
            Err(error) => return Err(error.into()),
            Ok(_) => (),
        }
        let activity = if nonblocking {
            match try_open_existing_locked(&root.join(REFERENCE_ACTIVITY_FILE), LockMode::Shared) {
                Ok(Some(guard)) => guard,
                Ok(None) => return Ok(None),
                Err(error) => return Err(error),
            }
        } else {
            // Existing-only shared handle; no lock creation can repair proof.
            super::locks::open_existing_shared_coordination(&root.join(REFERENCE_ACTIVITY_FILE))?
        };
        let serial = if nonblocking {
            match try_open_existing_locked(&root.join(REFERENCE_SERIAL_FILE), LockMode::Exclusive) {
                Ok(Some(guard)) => guard,
                Ok(None) => return Ok(None),
                Err(error) => return Err(error),
            }
        } else {
            super::locks::open_existing_exclusive(&root.join(REFERENCE_SERIAL_FILE))?
        };
        let mut epoch = read_reference_epoch(root)?;
        if !activity.is_current()?
            || !serial.is_current()?
            || !epoch_root_matches(root, &epoch.record, Some(held_root_use))?
        {
            return Err(invalid("reference_epoch_incarnation_changed"));
        }
        let mismatch = match expected {
            Some(domain) => !domain.revalidate()? || epoch.record.scope != domain.scope,
            None => false,
        };
        if !epoch.record.covered {
            return Ok(Some(Self {
                guard: Some(activity),
                #[cfg(test)]
                reason: Some("reference_coverage_unverified".into()),
                producer_binding: None,
            }));
        }
        epoch.record.counter = epoch
            .record
            .counter
            .checked_add(1)
            .ok_or_else(|| invalid("reference_epoch_exhausted"))?;
        if mismatch {
            epoch.record.covered = false;
        }
        let path = root.join(REFERENCE_EPOCH_FILE);
        let mut file = OpenOptions::new().read(true).write(true).open(&path)?;
        if super::locks::file_identity(&file)? != epoch.file {
            return Err(invalid("reference_epoch_identity_changed"));
        }
        file.seek(SeekFrom::Start(0))?;
        file.write_all(&encode_reference_epoch(&epoch.record)?)?;
        file.sync_all()?;
        if path_identity(&path)? != epoch.file || !activity.is_current()? || !serial.is_current()? {
            return Err(invalid("reference_epoch_identity_changed"));
        }
        Ok(Some(Self {
            guard: Some(activity),
            #[cfg(test)]
            reason: mismatch.then(|| "reference_domain_mismatch".into()),
            producer_binding: (!mismatch).then_some(ArtifactRootProducerBinding {
                root: epoch.record.root,
                coordination: epoch.record.use_lock,
                incarnation: epoch.record.use_incarnation,
                cohort: epoch.record.cohort,
            }),
        }))
    }
}

/// Scope-bound producer activity. Missing old coverage permits ordinary work
/// only as untracked; it can never authorize canonical artifact collection.
#[derive(Debug)]
pub(crate) struct ReferenceMutation<'a> {
    _root_use: Option<LockedFile>,
    activity: ReferenceActivity,
    borrowed_root_use: Option<&'a ArtifactUseLease>,
}
impl ReferenceMutation<'static> {
    /// Producing paths may create a previously absent artifact root. Acquire
    /// and retain its real use guard BEFORE any data effect, so a concurrent
    /// domain initializer cannot bless an in-flight untracked producer.
    pub(crate) fn begin_producing(root: &Path) -> Result<Self, NativeError> {
        let producer = ArtifactUseLease::acquire_shared(root)?;
        Ok(Self {
            _root_use: Some(producer.lock),
            activity: producer
                .reference_activity
                .unwrap_or_else(|| ReferenceActivity::untracked("reference_epoch_missing")),
            borrowed_root_use: None,
        })
    }

    pub(crate) fn begin_existing(root: &Path) -> Result<Self, NativeError> {
        Self::begin(root, None, false)?.ok_or_else(|| invalid("reference_activity_in_use"))
    }
    pub(crate) fn begin_in_domain(domain: &ReferenceDomain) -> Result<Self, NativeError> {
        Self::begin(&domain.artifact_root, Some(domain), false)?
            .ok_or_else(|| invalid("reference_activity_in_use"))
    }
    pub(crate) fn try_begin_in_domain(
        domain: &ReferenceDomain,
    ) -> Result<Option<Self>, NativeError> {
        Self::begin(&domain.artifact_root, Some(domain), true)
    }
    fn begin(
        root: &Path,
        expected: Option<&ReferenceDomain>,
        nonblocking: bool,
    ) -> Result<Option<Self>, NativeError> {
        let root = absolute(root)?;
        let root_use = if nonblocking {
            match try_open_existing_locked(&root.join(".use.lock"), LockMode::Shared) {
                Ok(Some(guard)) => guard,
                Ok(None) => return Ok(None),
                Err(error) => {
                    if !matches!(fs::symlink_metadata(root.join(REFERENCE_EPOCH_FILE)), Err(ref probe) if probe.kind() == std::io::ErrorKind::NotFound)
                    {
                        return Err(error);
                    }
                    return Ok(Some(Self {
                        _root_use: None,
                        activity: ReferenceActivity::untracked("reference_root_unverifiable"),
                        borrowed_root_use: None,
                    }));
                }
            }
        } else {
            match super::locks::open_existing_shared_coordination(&root.join(".use.lock")) {
                Ok(guard) => guard,
                Err(error) => {
                    if !matches!(fs::symlink_metadata(root.join(REFERENCE_EPOCH_FILE)), Err(ref probe) if probe.kind() == std::io::ErrorKind::NotFound)
                    {
                        return Err(error);
                    }
                    return Ok(Some(Self {
                        _root_use: None,
                        activity: ReferenceActivity::untracked("reference_root_unverifiable"),
                        borrowed_root_use: None,
                    }));
                }
            }
        };
        let Some(activity) = ReferenceActivity::begin(&root, expected, nonblocking, &root_use)?
        else {
            return Ok(None);
        };
        Ok(Some(Self {
            _root_use: Some(root_use),
            activity,
            borrowed_root_use: None,
        }))
    }
}
impl Drop for ReferenceMutation<'_> {
    fn drop(&mut self) {
        drop(self.activity.guard.take());
        drop(self._root_use.take());
    }
}

/// Same-root producer provenance, never cleanup/destination authority. Fields
/// cannot be reconstructed from a bool, path, serialized record or root name.
/// Both real guards are borrowed from the live mutation; no ownership escapes.
#[derive(Debug)]
pub(crate) struct ArtifactRootProducerCapability<'a> {
    root: &'a Path,
    root_use: &'a LockedFile,
    activity: &'a LockedFile,
    binding: ArtifactRootProducerBinding,
    _not_send_sync: std::marker::PhantomData<std::rc::Rc<()>>,
}
impl ArtifactRootProducerCapability<'_> {
    pub(crate) fn root(&self) -> &Path {
        self.root
    }
    pub(crate) fn root_identity(&self) -> FileIdentity {
        self.binding.root
    }
    pub(crate) fn coordination_identity(&self) -> FileIdentity {
        self.binding.coordination
    }
    pub(crate) fn incarnation(&self) -> [u8; 32] {
        self.binding.incarnation
    }
    pub(crate) fn cohort_identity(&self) -> FileIdentity {
        self.binding.cohort
    }

    /// Existing-only checks. A failed optional attestation must not be promoted
    /// into a mandatory primary publication/read error by its consumer.
    pub(crate) fn revalidate(&self) -> Result<bool, NativeError> {
        if directory_identity(self.root)? != self.binding.root
            || !self
                .root_use
                .verifies(&self.root.join(".use.lock"), self.root_use.mode())?
            || self.root_use.identity()? != self.binding.coordination
            || self.root_use.coordination_incarnation()? != Some(self.binding.incarnation)
            || !self
                .activity
                .verifies(&self.root.join(REFERENCE_ACTIVITY_FILE), LockMode::Shared)?
        {
            return Ok(false);
        }
        let path = self.root.join(".use-cohort.json");
        if !real_path(&path) {
            return Ok(false);
        }
        reject_file_alias(&path)?;
        let file = fs::File::open(&path)?;
        if super::locks::file_identity(&file)? != self.binding.cohort
            || path_identity(&path)? != self.binding.cohort
        {
            return Ok(false);
        }
        let stamp =
            super::locks::FixedFileStamp::capture(&file, super::locks::FixedControlKind::File)
                .map_err(|_| invalid("artifact_producer_cohort_changed"))?;
        let len = file.metadata()?.len();
        if len > 1024 {
            return Ok(false);
        }
        let mut bytes = [0; 1024];
        (&file).read_exact(&mut bytes[..len as usize])?;
        let Ok(record) = serde_json::from_slice::<ArtifactCohortRecord>(&bytes[..len as usize])
        else {
            return Ok(false);
        };
        stamp
            .recheck(&file)
            .map_err(|_| invalid("artifact_producer_cohort_changed"))?;
        Ok(record.version == 2
            && record.root == self.binding.root
            && record.coordination == self.binding.coordination
            && record.coordination_incarnation == self.binding.incarnation
            && file.metadata()?.len() == len
            && path_identity(&path)? == self.binding.cohort
            && self.root_use.is_current()?
            && self.activity.is_current()?)
    }
}

impl ReferenceMutation<'_> {
    pub(crate) fn artifact_root_producer_capability(
        &self,
    ) -> Result<Option<ArtifactRootProducerCapability<'_>>, NativeError> {
        let Some(binding) = self.activity.producer_binding else {
            return Ok(None);
        };
        let Some(activity) = self.activity.guard.as_ref() else {
            return Ok(None);
        };
        let root_use = self
            ._root_use
            .as_ref()
            .or_else(|| self.borrowed_root_use.map(|lease| &lease.lock));
        let Some(root_use) = root_use else {
            return Ok(None);
        };
        let Some(root) = root_use.path().parent() else {
            return Ok(None);
        };
        let capability = ArtifactRootProducerCapability {
            root,
            root_use,
            activity,
            binding,
            _not_send_sync: std::marker::PhantomData,
        };
        if !capability.revalidate()? {
            return Ok(None);
        }
        Ok(Some(capability))
    }

    #[cfg(test)]
    pub(crate) fn tracked(&self) -> bool {
        self.activity.reason.is_none()
    }
    #[cfg(test)]
    pub(crate) fn pending_reason(&self) -> Option<&str> {
        self.activity.reason.as_deref()
    }
}

#[derive(Debug)]
#[cfg(test)]
// Fixed inline protocol/lease state: boxing would add a separately accounted allocation.
#[allow(clippy::large_enum_variant)]
pub(crate) enum MaintenanceAdmission<'a> {
    Acquired(MaintenanceLease<'a>),
    Deferred(String),
    Unknown(String),
}

#[derive(Debug)]
#[cfg(test)]
enum DestinationWriter<'a> {
    Owned(WriterLease),
    Borrowed(&'a WriterLease),
}
#[cfg(test)]
impl DestinationWriter<'_> {
    fn lease(&self) -> &WriterLease {
        match self {
            Self::Owned(lease) => lease,
            Self::Borrowed(lease) => lease,
        }
    }
}

/// A current-cohort lease can be acquired before legacy migration is approved.
/// `cohort_verified` establishes destination-wide controlled migration;
/// `artifact_cohort_verified` establishes root-only producer provenance. S3 owns
/// confirmation policy and persistence, using `cohort_record` under this lease.
#[derive(Debug)]
#[cfg(test)]
pub(crate) struct MaintenanceLease<'a> {
    writer: DestinationWriter<'a>,
    writer_path: PathBuf,
    state_path: Option<PathBuf>,
    artifact: ArtifactUseLease,
    _database: Vec<DatabaseUseLease>,
    _workers: Vec<LockedFile>,
    _phases: Vec<LockedFile>,
    target: MaintenanceTarget,
    binding: ObservedBinding,
}
#[cfg(test)]
impl MaintenanceLease<'_> {
    /// Invalidation only. A future prepared transition must validate its old
    /// epoch under this authority BEFORE calling; this is not a deletion seal.
    pub(crate) fn begin_reference_mutation(&self) -> Result<ReferenceMutation<'_>, NativeError> {
        self.artifact.revalidate()?;
        let activity =
            ReferenceActivity::begin(&self.artifact.root, None, false, &self.artifact.lock)?
                .ok_or_else(|| invalid("reference_activity_in_use"))?;
        Ok(ReferenceMutation {
            _root_use: None,
            activity,
            borrowed_root_use: Some(&self.artifact),
        })
    }

    pub(crate) fn target(&self) -> &MaintenanceTarget {
        &self.target
    }

    pub(crate) fn revalidate(&self) -> Result<(), NativeError> {
        if !self
            .writer
            .lease()
            .verifies(&self.writer_path, LockMode::Exclusive)?
        {
            return Err(invalid("writer_identity_changed"));
        }
        self.artifact.revalidate()?;
        if observe_binding(&self.target).map_err(invalid)? != self.binding
            || bound_roles_overlap(&self.target, &self.binding)
        {
            return Err(invalid("destination_binding_changed"));
        }
        for guard in self._workers.iter().chain(&self._phases) {
            if !guard.is_current()? {
                return Err(invalid("worker_or_phase_identity_changed"));
            }
        }
        for guard in &self._database {
            guard.revalidate()?;
        }
        Ok(())
    }

    /// Root provenance does not establish destination-wide legacy quiescence.
    pub(crate) fn artifact_cohort_verified(&self) -> Result<bool, NativeError> {
        self.revalidate()?;
        self.artifact.cohort_verified()
    }

    #[cfg(test)]
    pub(crate) fn cohort_verified(&self) -> Result<bool, NativeError> {
        self.revalidate()?;
        if self.artifact.lock.coordination_incarnation()?.is_none() {
            return Ok(false);
        }
        let expected = self.cohort_record()?;
        let path = self.cohort_record_path();
        if !real_path(&path) {
            return Ok(false);
        }
        reject_file_alias(&path)?;
        let identity = path_identity(&path)?;
        let file = fs::File::open(&path)?;
        if super::locks::file_identity(&file)? != identity {
            return Ok(false);
        }
        let observed: DestinationCohortRecord = match serde_json::from_reader(&file) {
            Ok(record) => record,
            Err(_) => return Ok(false),
        };
        Ok(path_identity(&path)? == identity && observed == expected)
    }

    /// Short metadata-only state transition. The caller must prepare validation
    /// and traversal outside this closure. Contention never waits under writer.
    pub(crate) fn with_state_lock<T>(
        &self,
        transition: impl FnOnce() -> Result<T, NativeError>,
    ) -> Result<Option<T>, NativeError> {
        self.revalidate()?;
        let _state = if let Some(path) = &self.state_path {
            let Some(lease) = try_open_locked_in_existing_parent(path, LockMode::Exclusive)? else {
                return Ok(None);
            };
            Some(lease)
        } else {
            None
        };
        transition().map(Some)
    }

    /// Data for S3's durable, explicit controlled-migration record. Returning
    /// this value does not write it or authorize legacy retirement by itself.
    pub(crate) fn cohort_record(&self) -> Result<DestinationCohortRecord, NativeError> {
        self.revalidate()?;
        let pair = self
            .target
            .direct_pair
            .clone()
            .or(self.binding.current_direct.clone());
        let (database, manifest) = match &pair {
            Some(pair) => (
                optional_resource_identity(&pair.database)?,
                optional_resource_identity(&pair.manifest)?,
            ),
            None => (None, None),
        };
        Ok(DestinationCohortRecord {
            version: 2,
            writer_path: self.writer_path.clone(),
            repository: path_identity(&self.target.repository_root)?,
            destination_root: directory_identity(
                self.writer_path
                    .parent()
                    .ok_or_else(|| invalid("destination_parent_missing"))?,
            )?,
            writer: self.writer.lease().identity()?,
            artifact_root: self.artifact.identity,
            artifact_coordination: self.artifact.lock.identity()?,
            artifact_incarnation: self
                .artifact
                .lock
                .coordination_incarnation()?
                .ok_or_else(|| invalid("artifact_coordination_incarnation_unknown"))?,
            direct_pair: pair,
            database,
            manifest,
            resource_use: self
                ._database
                .iter()
                .map(DatabaseUseLease::exclusive_proof)
                .collect::<Result<_, _>>()?,
            origin: DestinationCohortOrigin::ControlledMigration,
        })
    }

    /// S3 may persist this data only after proving fresh creation and durable
    /// coherent ACTIVE publication. It grants no operator-confirmation status
    /// and covers only these exact files/generation, never legacy siblings.
    pub(crate) fn publication_cohort_record(
        &self,
        database: &DatabaseUseLease,
        manifest: &DatabaseUseLease,
    ) -> Result<PublicationCohortRecord, NativeError> {
        self.revalidate()?;
        let database = database.exclusive_proof()?;
        let manifest = manifest.exclusive_proof()?;
        if database.file.is_none() || manifest.file.is_none() {
            return Err(invalid("publication_files_missing"));
        }
        let pair = self
            .target
            .direct_pair
            .as_ref()
            .or(self.binding.current_direct.as_ref());
        let scope = if let Some(pair) = pair {
            if database.resource != absolute(&pair.database)?
                || manifest.resource != absolute(&pair.manifest)?
            {
                return Err(invalid("publication_wrong_direct_destination"));
            }
            PublicationScope::Direct(pair.clone())
        } else {
            let generation = database
                .resource
                .parent()
                .ok_or_else(|| invalid("publication_generation_missing"))?;
            let generations = self.binding.storage.join("generations");
            if database.resource != generation.join("graph.ldb")
                || manifest.resource != generation.join("manifest.json")
                || !real_path(generation)
                || !same_physical_path(
                    generation
                        .parent()
                        .ok_or_else(|| invalid("generation_parent_missing"))?,
                    &generations,
                )
            {
                return Err(invalid("publication_wrong_managed_generation"));
            }
            let name = generation
                .file_name()
                .and_then(|name| name.to_str())
                .and_then(|name| name.strip_prefix("gen-"))
                .ok_or_else(|| invalid("publication_generation_name_invalid"))?;
            super::layout::generation::validate_generation_id(name)?;
            PublicationScope::ManagedGeneration {
                root: generation.to_owned(),
                identity: directory_identity(generation)?,
            }
        };
        Ok(PublicationCohortRecord {
            version: 2,
            origin: PublicationCohortOrigin::GuardedPublication,
            repository: path_identity(&self.target.repository_root)?,
            writer_path: self.writer_path.clone(),
            writer: self.writer.lease().identity()?,
            artifact_root: self.artifact.identity,
            artifact_coordination: self.artifact.lock.identity()?,
            artifact_incarnation: self.artifact.lock.coordination_incarnation()?,
            scope,
            database,
            manifest,
        })
    }

    pub(crate) fn direct_publication_cohort_record(
        &self,
    ) -> Result<PublicationCohortRecord, NativeError> {
        let database = self
            ._database
            .first()
            .ok_or_else(|| invalid("not_a_direct_destination"))?;
        let manifest = self
            ._database
            .get(1)
            .ok_or_else(|| invalid("not_a_direct_destination"))?;
        self.publication_cohort_record(database, manifest)
    }

    pub(crate) fn publication_cohort_verified(
        &self,
        record: &PublicationCohortRecord,
        database: &DatabaseUseLease,
        manifest: &DatabaseUseLease,
    ) -> Result<bool, NativeError> {
        Ok(self
            .verified_publication_cohort(record, database, manifest)?
            .is_some())
    }

    /// Informational records remain available for untracked roots. Cleanup
    /// origin/admission must instead receive this typed, actually nonce-bound
    /// capability; neither v1 nor None==None equality establishes ownership.
    pub(crate) fn verified_publication_cohort<'a>(
        &'a self,
        record: &'a PublicationCohortRecord,
        database: &DatabaseUseLease,
        manifest: &DatabaseUseLease,
    ) -> Result<Option<VerifiedPublicationCohort<'a>>, NativeError> {
        if record.version != 2
            || record.artifact_incarnation.is_none()
            || !self.artifact.cohort_verified()?
        {
            return Ok(None);
        }
        let current = self.publication_cohort_record(database, manifest)?;
        if current.artifact_incarnation.is_none() || *record != current {
            return Ok(None);
        }
        Ok(Some(VerifiedPublicationCohort {
            _record: record,
            _artifact: &self.artifact,
        }))
    }

    pub(crate) fn direct_publication_cohort_verified(
        &self,
        record: &PublicationCohortRecord,
    ) -> Result<bool, NativeError> {
        let database = self
            ._database
            .first()
            .ok_or_else(|| invalid("not_a_direct_destination"))?;
        let manifest = self
            ._database
            .get(1)
            .ok_or_else(|| invalid("not_a_direct_destination"))?;
        self.publication_cohort_verified(record, database, manifest)
    }

    pub(crate) fn cohort_record_path(&self) -> PathBuf {
        self.writer_path.with_extension("maintenance-cohort.json")
    }
}

#[derive(Debug)]
#[cfg(test)]
pub(crate) struct VerifiedPublicationCohort<'a> {
    _record: &'a PublicationCohortRecord,
    _artifact: &'a ArtifactUseLease,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[cfg(test)]
pub(crate) struct PublicationCohortRecord {
    version: u32,
    origin: PublicationCohortOrigin,
    repository: FileIdentity,
    writer_path: PathBuf,
    writer: FileIdentity,
    artifact_root: FileIdentity,
    artifact_coordination: FileIdentity,
    #[serde(default)]
    artifact_incarnation: Option<[u8; 32]>,
    scope: PublicationScope,
    database: DatabaseUseProof,
    manifest: DatabaseUseProof,
}
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
#[cfg(test)]
enum PublicationCohortOrigin {
    GuardedPublication,
}
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
#[cfg(test)]
enum PublicationScope {
    Direct(DirectPair),
    ManagedGeneration {
        root: PathBuf,
        identity: FileIdentity,
    },
}

/// S3 persists this record only after its explicit operator-controlled protocol.
/// A normal producer never emits destination-wide migration authority. Exact
/// Direct file identities invalidate the record after replacement/publication;
/// S3 owns the new publication's ACTIVE incarnation and subsequent eligibility.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[cfg(test)]
pub(crate) struct DestinationCohortRecord {
    version: u32,
    writer_path: PathBuf,
    repository: FileIdentity,
    destination_root: FileIdentity,
    writer: FileIdentity,
    artifact_root: FileIdentity,
    artifact_coordination: FileIdentity,
    artifact_incarnation: [u8; 32],
    direct_pair: Option<DirectPair>,
    database: Option<FileIdentity>,
    manifest: Option<FileIdentity>,
    resource_use: Vec<DatabaseUseProof>,
    origin: DestinationCohortOrigin,
}
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
#[cfg(test)]
enum DestinationCohortOrigin {
    ControlledMigration,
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

/// Pure, noncreating observation held through the inventory scans. The caller
/// may release state.lock before traversal; writer/use ownership and repeated
/// tree observations remain necessary and uncertainty stays partial.
#[cfg(test)]
pub(crate) fn observe_artifact_cohort(
    root: &Path,
) -> Result<Option<ArtifactUseLease>, NativeError> {
    let root = absolute(root)?;
    let identity = directory_identity(&root)?;
    let Some(lock) = try_open_existing_locked(&root.join(".use.lock"), LockMode::Exclusive)? else {
        return Ok(None);
    };
    let lease = ArtifactUseLease {
        root,
        identity,
        lock,
        reference_activity: None,
        legacy_source: None,
    };
    if lease.cohort_verified()? {
        Ok(Some(lease))
    } else {
        Ok(None)
    }
}

#[cfg(test)]
pub(crate) fn claim_maintenance(
    target: &MaintenanceTarget,
) -> Result<MaintenanceAdmission<'static>, NativeError> {
    claim(target, None)
}
#[cfg(test)]
pub(crate) fn claim_maintenance_with_owned<'a>(
    target: &MaintenanceTarget,
    writer: &'a WriterLease,
) -> Result<MaintenanceAdmission<'a>, NativeError> {
    claim(target, Some(writer))
}

#[cfg(test)]
fn claim<'a>(
    target: &MaintenanceTarget,
    owned: Option<&'a WriterLease>,
) -> Result<MaintenanceAdmission<'a>, NativeError> {
    let binding = match observe_binding(target) {
        Ok(binding) => binding,
        Err(reason) => return Ok(MaintenanceAdmission::Unknown(reason)),
    };
    if bound_roles_overlap(target, &binding) {
        return Ok(MaintenanceAdmission::Unknown(
            "managed_direct_storage_role_overlap".into(),
        ));
    }
    // Explicit Direct selection names its own destination. Otherwise managed
    // storage takes precedence when configured; default-only installs use Direct.
    let direct = target
        .direct_pair
        .clone()
        .or(binding.current_direct.clone());
    let (
        writer_path,
        worker_path,
        worker_state,
        workers_root,
        phase_root,
        state_path,
        artifact_root,
    ) = if let Some(pair) = &direct {
        let layout = DirectLayout::new(&pair.database, &pair.manifest);
        (
            layout.writer_lock_path(),
            layout.worker_lock_path(),
            layout.worker_state_path(),
            layout.worker_workspace_root_path(),
            layout.phase_workspace_root(),
            None,
            layout.artifact_root_path(),
        )
    } else {
        let layout = ManagedLayout::new(&binding.storage);
        (
            layout.writer_lock_path(),
            layout.worker_lock_path(),
            layout.worker_state_path(),
            binding.storage.join("workers"),
            layout.phase_workspace_root(),
            Some(layout.state_lock_path()),
            layout.artifacts_root(),
        )
    };
    if !real_path(writer_path.parent().unwrap_or_else(|| Path::new(".")))
        || !real_path(&artifact_root)
    {
        return Ok(MaintenanceAdmission::Unknown(
            "destination_missing_or_symlinked".into(),
        ));
    }
    let writer = if let Some(writer) = owned {
        if !writer.verifies(&writer_path, LockMode::Exclusive)? {
            return Err(invalid("owned_writer_wrong_destination_or_mode"));
        }
        DestinationWriter::Borrowed(writer)
    } else {
        let Some(writer) = try_open_locked_in_existing_parent(&writer_path, LockMode::Exclusive)?
        else {
            return Ok(MaintenanceAdmission::Deferred("writer_in_use".into()));
        };
        DestinationWriter::Owned(writer)
    };
    let Some(worker) = try_open_locked_in_existing_parent(&worker_path, LockMode::Exclusive)?
    else {
        return Ok(MaintenanceAdmission::Deferred("worker_in_use".into()));
    };
    let mut phases = Vec::new();
    for root in [&workers_root, &phase_root] {
        if let Err(reason) = guard_registry(root, &mut phases) {
            return Ok(if reason == "startup_in_use" {
                MaintenanceAdmission::Deferred(reason)
            } else {
                MaintenanceAdmission::Unknown(reason)
            });
        }
    }
    // Legacy v1 is not process authority; preserve its evidence until controlled
    // migration. v2 can only be idle when the existing guardian proves emptiness.
    let worker_metadata = match fs::symlink_metadata(&worker_state) {
        Ok(metadata) => Some(metadata),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => None,
        Err(_) => {
            return Ok(MaintenanceAdmission::Unknown(
                "worker_state_inspection_unknown".into(),
            ))
        }
    };
    if let Some(metadata) = worker_metadata {
        if !metadata.is_file()
            || metadata.file_type().is_symlink()
            || !real_path(&worker_state)
            || reject_file_alias(&worker_state).is_err()
        {
            return Ok(MaintenanceAdmission::Unknown(
                "worker_state_identity_unknown".into(),
            ));
        }
        let value: serde_json::Value = match fs::File::open(&worker_state)
            .map_err(NativeError::from)
            .and_then(|f| serde_json::from_reader(f).map_err(NativeError::from))
        {
            Ok(v) => v,
            Err(_) => {
                return Ok(MaintenanceAdmission::Unknown(
                    "worker_state_unreadable".into(),
                ))
            }
        };
        if value.get("version").and_then(|v| v.as_u64()) == Some(2) {
            let descriptor: BuildDescriptorV2 = match serde_json::from_value(value) {
                Ok(d) => d,
                Err(_) => {
                    return Ok(MaintenanceAdmission::Unknown(
                        "worker_descriptor_unknown".into(),
                    ))
                }
            };
            if !matches!(probe_descriptor(&descriptor), Ok(true)) {
                return Ok(MaintenanceAdmission::Unknown(
                    "worker_containment_unknown".into(),
                ));
            }
        } else {
            return Ok(MaintenanceAdmission::Unknown(
                "legacy_quiescence_required".into(),
            ));
        }
    }
    let mut databases = Vec::new();
    if let Some(pair) = &direct {
        for path in [&pair.database, &pair.manifest] {
            if !real_path(path.parent().unwrap_or_else(|| Path::new(".")))
                || reject_file_alias(path).is_err()
            {
                return Ok(MaintenanceAdmission::Unknown(
                    "direct_resource_identity_unknown".into(),
                ));
            }
        }
        if resources_overlap(&pair.database, &pair.manifest) {
            return Ok(MaintenanceAdmission::Unknown(
                "direct_pair_resource_overlap".into(),
            ));
        }
        if let Some(reason) = overlapping_pairs(target, pair)? {
            return Ok(MaintenanceAdmission::Unknown(reason));
        }
        let Some(group) = DatabaseUseLease::try_exclusive_many(&[&pair.database, &pair.manifest])?
        else {
            return Ok(MaintenanceAdmission::Deferred(
                "database_parent_in_use".into(),
            ));
        };
        databases = group;
    }
    let Some(artifact) = ArtifactUseLease::try_exclusive(&artifact_root)? else {
        return Ok(MaintenanceAdmission::Deferred(
            "artifact_root_in_use".into(),
        ));
    };
    let lease = MaintenanceLease {
        writer,
        writer_path,
        state_path,
        artifact,
        _database: databases,
        _workers: vec![worker],
        _phases: phases,
        target: target.clone(),
        binding,
    };
    lease.revalidate()?;
    Ok(MaintenanceAdmission::Acquired(lease))
}

/// Hold every existing lifecycle lease through detachment; no retirement or
/// deletion is performed here. Missing lease beside startup/launch state is
/// unknown, and existing v1/ambiguous guardian evidence is preserved unchanged.
#[cfg(test)]
fn guard_registry(root: &Path, guards: &mut Vec<LockedFile>) -> Result<(), String> {
    let metadata = match fs::symlink_metadata(root) {
        Ok(m) => m,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(e) => return Err(e.to_string()),
    };
    if metadata.file_type().is_symlink() || !metadata.is_dir() {
        return Err("phase_registry_identity_unknown".into());
    }
    if root
        .file_name()
        .and_then(|n| n.to_str())
        .is_some_and(|n| n.starts_with(".lifecycle-"))
    {
        let lease = try_open_existing_locked(&root.join("lease"), LockMode::Exclusive)
            .map_err(|e| format!("startup_lease_unknown: {e}"))?
            .ok_or("startup_in_use")?;
        if !super::containment::lifecycle_empty_with_owned(root, &lease)? {
            return Err("phase_containment_unknown".into());
        }
        guards.push(lease);
        return Ok(());
    }
    let mut has_files = false;
    let mut has_lifecycle = false;
    for entry in fs::read_dir(root).map_err(|e| e.to_string())? {
        let entry = entry.map_err(|e| e.to_string())?;
        let ty = entry.file_type().map_err(|e| e.to_string())?;
        if ty.is_symlink() {
            return Err("phase_registry_symlink".into());
        }
        if ty.is_dir() {
            has_lifecycle |= entry
                .file_name()
                .to_str()
                .is_some_and(|name| name.starts_with(".lifecycle-"));
            guard_registry(&entry.path(), guards)?;
        } else {
            has_files = true;
        }
    }
    if has_files && !has_lifecycle {
        return Err("phase_execution_evidence_without_lifecycle".into());
    }
    Ok(())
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
fn overlapping_pairs(
    target: &MaintenanceTarget,
    pair: &DirectPair,
) -> Result<Option<String>, NativeError> {
    let mut pairs = vec![default_direct(target)];
    for resource in [&pair.database, &pair.manifest] {
        let parent = resource
            .parent()
            .ok_or_else(|| invalid("resource_parent_missing"))?;
        for entry in fs::read_dir(parent)? {
            let entry = entry?;
            if entry
                .file_name()
                .to_string_lossy()
                .starts_with(".direct-registration-")
            {
                if !real_path(&entry.path()) || reject_file_alias(&entry.path()).is_err() {
                    return Ok(Some("direct_registration_identity_unknown".into()));
                }
                let record: PairRegistration =
                    match serde_json::from_slice(&fs::read(entry.path())?) {
                        Ok(record) => record,
                        Err(_) => return Ok(Some("direct_registration_invalid".into())),
                    };
                pairs.push(DirectPair {
                    database: record.database,
                    manifest: record.manifest,
                });
            }
        }
    }
    for other in pairs {
        if other == *pair {
            continue;
        }
        if resources_overlap(&other.database, &pair.database)
            || resources_overlap(&other.manifest, &pair.manifest)
            || resources_overlap(&other.database, &pair.manifest)
            || resources_overlap(&other.manifest, &pair.database)
        {
            return Ok(Some("direct_registered_pair_overlap".into()));
        }
    }
    Ok(None)
}
#[cfg(test)]
fn resources_overlap(a: &Path, b: &Path) -> bool {
    // Actual distinct physical files are positive evidence on a case-sensitive
    // filesystem. The conservative coordination-key fallback is for absent or
    // otherwise unproven identities, not a reason to conflate known files.
    if let (Ok(a), Ok(b)) = (path_identity(a), path_identity(b)) {
        return a == b;
    }
    same_physical_path(a, b)
        || match (database_lock_path(a, false), database_lock_path(b, false)) {
            (Ok((_, a)), Ok((_, b))) => a == b,
            _ => true,
        }
}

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
