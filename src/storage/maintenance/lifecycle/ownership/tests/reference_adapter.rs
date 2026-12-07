//! Detailed admission and cohort fixtures for the storage ownership tests.

use super::*;
use crate::storage::containment::{probe_descriptor, BuildDescriptorV2};
use crate::storage::inventory::{
    bound_roles_overlap, default_direct, observe_binding, real_path, same_physical_path,
    DirectPair, MaintenanceTarget, ObservedBinding,
};
use crate::storage::locks::{path_identity, LockMode, LockedFile, WriterLease};
use crate::storage::locks::{try_open_existing_locked, try_open_locked_in_existing_parent};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug)]
// Fixed inline protocol/lease state: boxing would add a separately accounted allocation.
#[allow(clippy::large_enum_variant)]
pub(crate) enum MaintenanceAdmission<'a> {
    Acquired(MaintenanceLease<'a>),
    Deferred(String),
    Unknown(String),
}

#[derive(Debug)]
enum DestinationWriter<'a> {
    Owned(WriterLease),
    Borrowed(&'a WriterLease),
}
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
pub(crate) struct MaintenanceLease<'a> {
    writer: DestinationWriter<'a>,
    writer_path: PathBuf,
    state_path: Option<PathBuf>,
    pub(super) artifact: ArtifactUseLease,
    _database: Vec<DatabaseUseLease>,
    _workers: Vec<LockedFile>,
    _phases: Vec<LockedFile>,
    target: MaintenanceTarget,
    binding: ObservedBinding,
}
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
        if crate::storage::locks::file_identity(&file)? != identity {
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
            crate::storage::layout::generation::validate_generation_id(name)?;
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
pub(crate) struct VerifiedPublicationCohort<'a> {
    _record: &'a PublicationCohortRecord,
    _artifact: &'a ArtifactUseLease,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub(crate) struct PublicationCohortRecord {
    pub(super) version: u32,
    origin: PublicationCohortOrigin,
    repository: FileIdentity,
    writer_path: PathBuf,
    writer: FileIdentity,
    artifact_root: FileIdentity,
    pub(super) artifact_coordination: FileIdentity,
    #[serde(default)]
    pub(super) artifact_incarnation: Option<[u8; 32]>,
    scope: PublicationScope,
    database: DatabaseUseProof,
    manifest: DatabaseUseProof,
}
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
enum PublicationCohortOrigin {
    GuardedPublication,
}
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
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
    pub(super) resource_use: Vec<DatabaseUseProof>,
    origin: DestinationCohortOrigin,
}
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
enum DestinationCohortOrigin {
    ControlledMigration,
}

/// Pure, noncreating observation held through the inventory scans. The caller
/// may release state.lock before traversal; writer/use ownership and repeated
/// tree observations remain necessary and uncertainty stays partial.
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

pub(crate) fn claim_maintenance(
    target: &MaintenanceTarget,
) -> Result<MaintenanceAdmission<'static>, NativeError> {
    claim(target, None)
}
pub(crate) fn claim_maintenance_with_owned<'a>(
    target: &MaintenanceTarget,
    writer: &'a WriterLease,
) -> Result<MaintenanceAdmission<'a>, NativeError> {
    claim(target, Some(writer))
}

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
        if !crate::storage::containment::lifecycle_empty_with_owned(root, &lease)? {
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
pub(super) fn resources_overlap(a: &Path, b: &Path) -> bool {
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
