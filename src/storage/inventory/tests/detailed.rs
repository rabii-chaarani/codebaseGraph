//! Detailed read-only reference observations used by the storage tests.

use fs2::FileExt;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::fs::{self, File, Metadata};
use std::path::{Component, Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use crate::storage::layout::generation::validate_generation_id;

use super::direct_geometry;
use super::metadata::{allocation, identity};
use super::paths::{physically_within, real_path};
use super::physical;
use super::{
    bound_roles_overlap_paths, default_direct, same_physical_path, DirectPair, MaintenanceTarget,
};

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub(crate) enum InventoryStatus {
    Complete,
    Partial,
    Busy,
    Missing,
    Invalid,
}
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub(crate) enum InventoryCategory {
    ActiveGraph,
    ActiveCache,
    LeasedGeneration,
    LiveRun,
    RecoveryEvidence,
    ArtifactTemporary,
    LegacyStaging,
    RetiredDirect,
    Coordination,
    Unknown,
}
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Disposition {
    Retain,
    PotentialReclamation,
    Deferred,
    Unknown,
}
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub(crate) struct InventoryEntry {
    pub path: PathBuf,
    pub category: InventoryCategory,
    pub disposition: Disposition,
    pub logical_bytes: Option<u64>,
    pub allocated_bytes: Option<u64>,
    pub files: u64,
    pub directories: u64,
    pub reason: String,
}
/// Byte sums count a physical identity once, in deterministic path order. Null
/// totals mean at least one size was unavailable; known subtotals remain useful.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
pub(crate) struct InventoryTotals {
    pub logical_bytes: Option<u64>,
    pub allocated_bytes: Option<u64>,
    pub known_logical_bytes: u64,
    pub known_allocated_bytes: u64,
    pub files: u64,
    pub directories: u64,
    pub duplicate_files: u64,
    pub measurements_complete: bool,
    pub observation_complete: bool,
}
#[derive(Debug, Serialize, Deserialize)]
pub(crate) struct StorageInventory {
    pub observed_at_unix_ms: u64,
    pub target: MaintenanceTarget,
    pub active_generation: Option<String>,
    pub status: InventoryStatus,
    pub entries: Vec<InventoryEntry>,
    pub totals: InventoryTotals,
    pub issues: Vec<String>,
    #[serde(skip)]
    _account: Option<DetailedAccount>,
}
struct DetailedAccount {
    _reservation: crate::storage::maintenance::collection::budget::MemoryReservation,
}
impl std::fmt::Debug for DetailedAccount {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str("DetailedAccount")
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Stamp {
    len: u64,
    modified: Option<SystemTime>,
    identity: Option<(u64, u64)>,
    changed: Option<(i64, i64)>,
    pub(super) kind: u8,
}
pub(super) fn stamp(m: &Metadata) -> Stamp {
    Stamp {
        len: m.len(),
        modified: m.modified().ok(),
        identity: identity(m),
        changed: changed(m),
        kind: if m.file_type().is_symlink() {
            2
        } else if m.is_dir() {
            1
        } else {
            0
        },
    }
}
#[cfg(unix)]
fn changed(m: &Metadata) -> Option<(i64, i64)> {
    use std::os::unix::fs::MetadataExt;
    Some((m.ctime(), m.ctime_nsec()))
}
#[cfg(not(unix))]
fn changed(_: &Metadata) -> Option<(i64, i64)> {
    None
}
fn read_observed<T: serde::de::DeserializeOwned>(path: &Path) -> Option<T> {
    if !real_path(path) {
        return None;
    }
    let before = fs::symlink_metadata(path).ok()?;
    // The detailed adapter is finite too; production byte observation below
    // streams arbitrary manifests under the shared account.
    if !before.is_file() || before.len() > 32 * 1024 {
        return None;
    }
    let file = File::open(path).ok()?;
    if stamp(&before) != stamp(&file.metadata().ok()?) {
        return None;
    }
    let value = serde_json::from_reader(std::io::BufReader::new(&file)).ok()?;
    if !real_path(path) || stamp(&before) != stamp(&fs::symlink_metadata(path).ok()?) {
        return None;
    }
    Some(value)
}

fn read_json(path: &Path) -> Option<serde_json::Value> {
    read_observed(path)
}
#[derive(Deserialize)]
struct ManifestKeyView {
    files: BTreeMap<String, ArtifactKeyView>,
}
#[derive(Deserialize)]
struct ArtifactKeyView {
    #[serde(default)]
    artifact_key: Option<String>,
}
fn read_manifest_keys(path: &Path) -> Option<BTreeSet<String>> {
    let manifest: ManifestKeyView = read_observed(path)?;
    let mut keys = BTreeSet::new();
    for entry in manifest.files.into_values() {
        if let Some(key) = entry.artifact_key {
            if !valid_key(&key) {
                return None;
            }
            keys.insert(key);
        }
    }
    Some(keys)
}
#[derive(Debug, PartialEq)]
pub(crate) struct ObservedBinding {
    pub(crate) storage: PathBuf,
    pub(crate) current_direct: Option<DirectPair>,
    config: Option<serde_json::Value>,
}
pub(super) fn reconcile_observation_roots(mut roots: Vec<PathBuf>) -> Vec<PathBuf> {
    roots.sort();
    let mut disjoint: Vec<PathBuf> = Vec::new();
    for candidate in roots {
        if disjoint
            .iter()
            .any(|root| physically_within(&candidate, root))
        {
            continue;
        }
        disjoint.retain(|root| !physically_within(root, &candidate));
        disjoint.push(candidate);
    }
    disjoint.sort();
    disjoint
}
pub(crate) fn bound_roles_overlap(target: &MaintenanceTarget, binding: &ObservedBinding) -> bool {
    bound_roles_overlap_paths(target, &binding.storage, binding.current_direct.as_ref())
}
fn observed_relative(path: &Path, root: &Path) -> Option<PathBuf> {
    if let Ok(relative) = path.strip_prefix(root) {
        return Some(relative.to_owned());
    }
    path.ancestors()
        .find(|ancestor| same_physical_path(ancestor, root))
        .and_then(|ancestor| path.strip_prefix(ancestor).ok())
        .map(Path::to_owned)
}
fn config_raw_path(
    config: &serde_json::Value,
    key: &str,
    config_path: &Path,
) -> Result<Option<PathBuf>, String> {
    let Some(value) = config.get(key) else {
        return Ok(None);
    };
    if value.is_null() {
        return Ok(None);
    }
    let value = value
        .as_str()
        .ok_or_else(|| format!("invalid_configuration_path_{key}"))?;
    let path = Path::new(value);
    let absolute = if path.is_absolute() {
        path.to_owned()
    } else {
        config_path
            .parent()
            .ok_or("configuration_parent_missing")?
            .join(path)
    };
    Ok(Some(absolute))
}
fn config_value_path(
    config: &serde_json::Value,
    key: &str,
    config_path: &Path,
) -> Result<Option<PathBuf>, String> {
    let Some(absolute) = config_raw_path(config, key, config_path)? else {
        return Ok(None);
    };
    // Validate the ORIGINAL traversal before using it for binding. Removing
    // `hop/..` first could conceal a symlink or nonexistent component and select
    // an unrelated lexical sibling. Preserve the validated spelling as well.
    if !real_path(&absolute) {
        return Err(format!("configuration_{key}_path_missing_or_symlinked"));
    }
    Ok(Some(absolute))
}
/// Revalidate supplied selectors rather than treating struct construction or
/// deserialization as proof of association. Conventional state has one exact
/// location; a configured root must be named by a currently repository-bound
/// config. Explicit Direct selectors preserve their raw lock/journal spelling.
pub(crate) fn observe_binding(target: &MaintenanceTarget) -> Result<ObservedBinding, String> {
    let conventional = target.repository_root.join(".codebaseGraph");
    if !target.repository_root.is_absolute()
        || !real_path(&target.repository_root)
        || target.state_root != conventional
    {
        return Err("invalid_repository_or_state_identity".into());
    }
    let default_config = conventional.join("config.json");
    let config_path = target.config_path.as_ref().unwrap_or(&default_config);
    let config = match fs::symlink_metadata(config_path) {
        Ok(_) => Some(read_json(config_path).ok_or("configuration_unreadable_or_invalid")?),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound && target.config_path.is_none() => None,
        _ => return Err("configuration_unreadable_or_invalid".into()),
    };
    let mut managed = false;
    let mut configured_storage = None;
    let default = default_direct(target);
    let mut configured_direct = default.clone();
    if let Some(config) = &config {
        if !config.is_object() {
            return Err("invalid_configuration_object".into());
        }
        let repository = config_value_path(config, "repo_root", config_path)?;
        if let Some(repository) = repository {
            if !real_path(&repository) || !same_physical_path(&repository, &target.repository_root)
            {
                return Err("configuration_repository_binding_mismatch".into());
            }
        } else if config_path != &default_config {
            return Err("external_configuration_repository_binding_required".into());
        }
        match config.get("schema_version").filter(|v| !v.is_null()) {
            Some(version) if matches!(version.as_u64(), Some(2 | 3)) => managed = true,
            Some(version) if version.as_u64() == Some(1) => (),
            None => (),
            _ => return Err("unsupported_configuration_schema".into()),
        }
        if managed {
            configured_storage = config_value_path(config, "storage_root", config_path)?;
        }
        configured_direct.database = config_raw_path(config, "database_path", config_path)?
            .unwrap_or(default.database.clone());
        configured_direct.manifest = config_raw_path(config, "manifest_path", config_path)?
            .unwrap_or(default.manifest.clone());
    }
    let default_storage = conventional.join("storage");
    let expected_storage = configured_storage.clone().unwrap_or(default_storage);
    let storage = target
        .storage_root
        .clone()
        .unwrap_or_else(|| expected_storage.clone());
    if physically_within(&target.repository_root, &storage)
        || physically_within(&conventional, &storage)
    {
        return Err("storage_root_overlaps_repository_or_state_ancestor".into());
    }
    if storage != expected_storage
        && !(real_path(&expected_storage)
            && real_path(&storage)
            && same_physical_path(&expected_storage, &storage))
    {
        return Err("managed_storage_repository_binding_required".into());
    }
    // A caller may select a repository-local pair. External pair observation
    // requires the repository-bound config to register those exact destinations.
    let current_direct = target
        .direct_pair
        .clone()
        .or_else(|| (!managed).then_some(configured_direct.clone()));
    if let Some(pair) = &current_direct {
        let local = pair.database.starts_with(&conventional)
            && pair.manifest.starts_with(&conventional)
            && !pair
                .database
                .components()
                .chain(pair.manifest.components())
                .any(|c| matches!(c, Component::ParentDir));
        if !local && (config.is_none() || pair != &configured_direct) {
            return Err("direct_destination_repository_binding_required".into());
        }
        if pair.database == pair.manifest {
            return Err("ambiguous_direct_pair_retained".into());
        }
    }
    Ok(ObservedBinding {
        storage,
        current_direct,
        config,
    })
}
fn classify_artifact(
    path: &Path,
    root: &Path,
    keys: &BTreeSet<String>,
) -> (InventoryCategory, Disposition, &'static str) {
    let parts: Vec<_> = path
        .strip_prefix(root)
        .unwrap_or(path)
        .iter()
        .map(|p| p.to_string_lossy())
        .collect();
    if parts
        .iter()
        .any(|p| p.starts_with(".tmp-") || p.starts_with(".replaced-"))
    {
        return (
            InventoryCategory::ArtifactTemporary,
            Disposition::Deferred,
            "artifact_producer_or_replacement_recovery_required",
        );
    }
    if parts.len() >= 2 && valid_key(&parts[1]) && parts[0] == parts[1][..2] {
        return if keys.contains(parts[1].as_ref()) {
            (
                InventoryCategory::ActiveCache,
                Disposition::Retain,
                "current_direct_manifest_artifact_key",
            )
        } else {
            (
                InventoryCategory::ActiveCache,
                Disposition::Deferred,
                "direct_key_execution_and_recovery_authority_required",
            )
        };
    }
    (
        InventoryCategory::Unknown,
        Disposition::Unknown,
        "unrecognized_direct_cache_state_retained",
    )
}

pub(super) struct Scan {
    pub(super) entries: Vec<InventoryEntry>,
    stamps: BTreeMap<PathBuf, Stamp>,
    duplicates: u64,
    issues: Vec<String>,
    retained_bytes: usize,
    limited: bool,
    memory: crate::storage::maintenance::collection::budget::CleanupMemory,
}
impl Scan {
    pub(super) fn new(
        memory: &crate::storage::maintenance::collection::budget::CleanupMemory,
    ) -> Self {
        Self {
            entries: Vec::new(),
            stamps: BTreeMap::new(),
            duplicates: 0,
            issues: Vec::new(),
            retained_bytes: 0,
            limited: false,
            memory: memory.clone(),
        }
    }
    pub(super) fn walk(&mut self, path: &Path) {
        let memory = self.memory.clone();
        let result = physical::path(path, &memory, &mut |entry| {
            let bytes = entry
                .path
                .as_os_str()
                .len()
                .saturating_mul(3)
                .saturating_add(1024);
            let next = self.retained_bytes.checked_add(bytes);
            if self.entries.len() >= 4096 || next.is_none_or(|n| n > 2 * 1024 * 1024) {
                return Err(physical::Problem::Limit);
            }
            self.retained_bytes = next.unwrap();
            let Some(metadata) = entry.metadata else {
                self.issues
                    .push(format!("unmeasurable {}", entry.path.display()));
                self.entries
                    .push(unknown(entry.path, "metadata_unavailable"));
                return Ok(false);
            };
            let mut observed = stamp(metadata);
            if let Some(identity) = entry.identity {
                observed.identity = Some(identity.fixed_words());
            }
            self.stamps.insert(entry.path.to_owned(), observed);
            if (!metadata.is_file() && !metadata.is_dir())
                || (metadata.is_dir() && entry.identity.is_none())
            {
                self.issues
                    .push(format!("untraversed {}", entry.path.display()));
                self.entries
                    .push(unknown(entry.path, "symlink_or_special_file_retained"));
                return Ok(false);
            }
            self.entries.push(InventoryEntry {
                path: entry.path.to_owned(),
                category: InventoryCategory::Unknown,
                disposition: Disposition::Unknown,
                logical_bytes: Some(if metadata.is_dir() { 0 } else { metadata.len() }),
                allocated_bytes: allocation(metadata),
                files: u64::from(metadata.is_file()),
                directories: u64::from(metadata.is_dir()),
                reason: "unrecognized_state_retained".into(),
            });
            Ok(true)
        });
        if let Err(problem) = result {
            match problem {
                physical::Problem::Limit => {
                    self.limited = true;
                    self.issues.push("inventory_resource_limit_retained".into());
                }
                physical::Problem::Cancelled => {
                    self.limited = true;
                    self.issues.push("inventory_cancelled_retained".into());
                }
                physical::Problem::Io(kind) => self
                    .issues
                    .push(format!("unreadable_directory {}: {kind:?}", path.display())),
            }
            if let Some(entry) = self.entries.iter_mut().find(|entry| entry.path == path) {
                entry.logical_bytes = None;
                entry.allocated_bytes = None;
            }
        }
    }
    fn finish(&mut self) {
        self.entries.sort_by(|a, b| a.path.cmp(&b.path));
        let mut seen = BTreeSet::new();
        for entry in &mut self.entries {
            if entry.files != 0
                && self
                    .stamps
                    .get(&entry.path)
                    .and_then(|stamp| stamp.identity)
                    .is_some_and(|identity| !seen.insert(identity))
            {
                self.duplicates += 1;
                entry.logical_bytes = Some(0);
                entry.allocated_bytes = Some(0);
                entry.files = 0;
                entry.reason = "physical_identity_counted_at_first_path".into();
            }
        }
    }
}

fn unknown(path: &Path, reason: &str) -> InventoryEntry {
    InventoryEntry {
        path: path.to_owned(),
        category: InventoryCategory::Unknown,
        disposition: Disposition::Unknown,
        logical_bytes: None,
        allocated_bytes: None,
        files: 0,
        directories: 0,
        reason: reason.into(),
    }
}

/// Observe only supplied repository state. All locks are opened without create;
/// plain File drops only release the observation locks, never run recovery.
pub(crate) fn inspect_storage(target: &MaintenanceTarget) -> StorageInventory {
    inspect_with_hook(target, || {})
}
pub(super) fn inspect_with_hook(
    target: &MaintenanceTarget,
    between_scans: impl FnOnce(),
) -> StorageInventory {
    let memory =
        crate::storage::maintenance::collection::budget::CleanupMemory::new(8 * 1024 * 1024).ok();
    let account = memory
        .as_ref()
        .and_then(|memory| memory.reserve(6 * 1024 * 1024).ok())
        .map(|reservation| DetailedAccount {
            _reservation: reservation,
        });
    let mut result = StorageInventory {
        observed_at_unix_ms: SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis()
            .try_into()
            .unwrap_or(u64::MAX),
        target: target.clone(),
        active_generation: None,
        status: InventoryStatus::Partial,
        entries: Vec::new(),
        totals: InventoryTotals::default(),
        issues: Vec::new(),
        _account: account,
    };
    let Some(memory) = memory.filter(|_| result._account.is_some()) else {
        result
            .issues
            .push("inventory_resource_limit_retained".into());
        return result;
    };
    let binding = match observe_binding(target) {
        Ok(binding) => binding,
        Err(reason) => {
            result.status = InventoryStatus::Invalid;
            result.issues.push(reason);
            return result;
        }
    };
    let storage = binding.storage.clone();
    let mut roots = Vec::new();
    match fs::symlink_metadata(&target.state_root) {
        Ok(m) if m.is_dir() && real_path(&target.state_root) => {
            roots.push(target.state_root.clone())
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            result.issues.push("state_root_missing".into())
        }
        _ => result.issues.push("invalid_state_root_retained".into()),
    }
    let valid_storage =
        real_path(&storage) && fs::symlink_metadata(&storage).is_ok_and(|m| m.is_dir());
    if valid_storage {
        if physically_within(&target.repository_root, &storage)
            || physically_within(&target.state_root, &storage)
        {
            result.status = InventoryStatus::Invalid;
            result
                .issues
                .push("storage_root_overlaps_repository_or_state_ancestor".into());
            return result;
        }
        if !roots.iter().any(|root| physically_within(&storage, root)) {
            roots.push(storage.clone());
        }
    }
    // Direct scope contains only exact registered files/cache, never its parent.
    let default = default_direct(target);
    let direct = binding.current_direct.as_ref().unwrap_or(&default);
    let mut direct_paths = direct_geometry::bundle_paths(&direct.database);
    direct_paths.push(direct.manifest.clone());
    let direct_artifacts = direct_geometry::artifact_root(direct);
    let mut recognized_direct = real_path(&direct.database)
        && real_path(&direct.manifest)
        && fs::symlink_metadata(&direct.database).is_ok_and(|m| m.is_file())
        && fs::symlink_metadata(&direct.manifest).is_ok_and(|m| m.is_file());
    if direct_paths.iter().any(|p| {
        fs::symlink_metadata(p)
            .is_ok_and(|m| m.file_type().is_symlink() || ambiguous_file_identity(&m))
    }) {
        recognized_direct = false;
        result
            .issues
            .push("ambiguous_direct_physical_identity_retained".into());
    }
    if binding.current_direct.is_some() {
        for path in direct_paths
            .iter()
            .chain(std::iter::once(&direct_artifacts))
        {
            if real_path(path)
                && fs::symlink_metadata(path).is_ok_and(|m| {
                    if path == &direct_artifacts {
                        m.is_dir()
                    } else {
                        m.is_file()
                    }
                })
                && !roots.iter().any(|root| physically_within(path, root))
            {
                roots.push(path.clone());
            }
        }
    }
    if bound_roles_overlap(target, &binding) {
        result.status = InventoryStatus::Invalid;
        result
            .issues
            .push("managed_direct_storage_role_overlap".into());
        return result;
    }
    let roots = reconcile_observation_roots(roots);
    if roots.is_empty() {
        result.status = InventoryStatus::Missing;
        result.issues.push("bound_storage_missing".into());
        return result;
    }
    let mut locks = Vec::new();
    let mut busy = false;
    if valid_storage {
        for name in ["writer.lock", "state.lock"] {
            let path = storage.join(name);
            match existing_shared_lock(&path) {
                Ok(file) => {
                    // Reader state sections remain short. Scans below recheck
                    // the pointer/tree and hold only non-reader-facing guards.
                    if name == "writer.lock" {
                        locks.push(file);
                    }
                }
                Err(e) => {
                    busy |= crate::storage::locks::is_lock_contended(&e);
                    result.issues.push(format!(
                        "observation_lock_unavailable {}: {e}",
                        path.display()
                    ));
                }
            }
        }
    }
    let artifact_roots = if binding.current_direct.is_some() {
        vec![direct_artifacts.clone()]
    } else {
        vec![storage.join("artifacts")]
    };
    let mut artifact_observations = Vec::new();
    for root in artifact_roots {
        match crate::storage::maintenance::lifecycle::ownership::observe_artifact_cohort(&root) {
            Ok(Some(guard)) => artifact_observations.push(guard),
            _ => result.issues.push("artifact_root_cohort_unverified".into()),
        }
    }
    let pointer = if valid_storage {
        read_json(&storage.join("active.json"))
    } else {
        None
    };
    result.active_generation = pointer
        .as_ref()
        .filter(|v| v.get("schema_version").and_then(|v| v.as_u64()) == Some(2))
        .and_then(|v| v.get("generation_id"))
        .and_then(|v| v.as_str())
        .filter(|s| validate_generation_id(s).is_ok())
        .map(str::to_owned);
    let mut keys = BTreeSet::new();
    if let Some(id) = &result.active_generation {
        let manifest = storage
            .join("generations")
            .join(format!("gen-{id}"))
            .join("manifest.json");
        match read_manifest_keys(&manifest) {
            Some(manifest_keys) => keys = manifest_keys,
            None => result
                .issues
                .push("active_manifest_unreadable_or_invalid".into()),
        }
    } else if binding.current_direct.is_none() {
        result
            .issues
            .push("active_pointer_missing_or_invalid".into());
    }
    let direct_keys = if binding.current_direct.is_some() && recognized_direct {
        read_manifest_keys(&direct.manifest)
    } else {
        None
    };
    if binding.current_direct.is_some() && direct_keys.is_none() {
        result
            .issues
            .push("current_direct_manifest_unreadable_or_invalid".into());
    }
    direct_paths.push(direct_artifacts.clone());
    let mut scan = Scan::new(&memory);
    for root in &roots {
        scan.walk(root);
    }
    scan.finish();
    let mut lease_observations = BTreeMap::new();
    for entry in &mut scan.entries {
        if entry.logical_bytes.is_none() {
            continue;
        }
        let (category, disposition, reason) = classify(
            &entry.path,
            &storage,
            result.active_generation.as_deref(),
            &keys,
            &target.state_root,
            recognized_direct && binding.current_direct.is_none(),
            &direct_paths,
        );
        if entry.reason != "physical_identity_counted_at_first_path" {
            entry.reason = reason.into();
        }
        entry.category = category;
        entry.disposition = disposition;
        if binding.current_direct.is_some() && recognized_direct {
            if entry.path.starts_with(&direct_artifacts) {
                let (category, disposition, reason) = classify_artifact(
                    &entry.path,
                    &direct_artifacts,
                    direct_keys.as_ref().unwrap_or(&BTreeSet::new()),
                );
                entry.category = category;
                entry.disposition = disposition;
                entry.reason = reason.into();
            } else if direct_paths
                .iter()
                .filter(|p| *p != &direct_artifacts)
                .any(|p| entry.path == *p)
            {
                entry.category = InventoryCategory::ActiveGraph;
                entry.disposition = Disposition::Retain;
                entry.reason = "current_selected_direct_bundle".into();
            }
        }
        if matches!(
            category,
            InventoryCategory::LeasedGeneration | InventoryCategory::LiveRun
        ) {
            if let Some(relative) = observed_relative(&entry.path, &storage) {
                let components: Vec<_> = relative.iter().collect();
                if components.len() >= 2 {
                    let lease_path = storage
                        .join(components[0])
                        .join(components[1])
                        .join("lease.lock");
                    entry.reason = match lease_observations
                        .entry(lease_path.clone())
                        .or_insert_with(|| lease_observation(&lease_path))
                    {
                        LeaseObservation::InUse => {
                            entry.disposition = Disposition::Retain;
                            "existing_lease_in_use_retained"
                        }
                        LeaseObservation::Available => {
                            "lease_available_execution_and_recovery_authority_still_required"
                        }
                        LeaseObservation::Unknown => {
                            "lease_missing_or_unverifiable_execution_may_survive"
                        }
                    }
                    .into();
                }
            }
        }
    }
    between_scans();
    let mut after = Scan::new(&memory);
    for root in &roots {
        after.walk(root);
    }
    after.finish();
    if scan.stamps != after.stamps
        || observe_binding(target).ok().as_ref() != Some(&binding)
        || direct_keys
            != (if binding.current_direct.is_some() && recognized_direct {
                read_manifest_keys(&direct.manifest)
            } else {
                None
            })
        || pointer
            != (if valid_storage {
                read_json(&storage.join("active.json"))
            } else {
                None
            })
    {
        result
            .issues
            .push("storage_changed_during_observation".into());
    }
    result.issues.extend(scan.issues);
    result.issues.extend(after.issues);
    result.entries = scan.entries;
    let mut totals = InventoryTotals {
        logical_bytes: Some(0),
        allocated_bytes: Some(0),
        duplicate_files: scan.duplicates,
        measurements_complete: true,
        ..Default::default()
    };
    for entry in &result.entries {
        totals.files = totals.files.saturating_add(entry.files);
        totals.directories = totals.directories.saturating_add(entry.directories);
        totals.logical_bytes = totals
            .logical_bytes
            .zip(entry.logical_bytes)
            .and_then(|(a, b)| a.checked_add(b));
        totals.allocated_bytes = totals
            .allocated_bytes
            .zip(entry.allocated_bytes)
            .and_then(|(a, b)| a.checked_add(b));
        totals.known_logical_bytes = totals
            .known_logical_bytes
            .saturating_add(entry.logical_bytes.unwrap_or(0));
        totals.known_allocated_bytes = totals
            .known_allocated_bytes
            .saturating_add(entry.allocated_bytes.unwrap_or(0));
    }
    totals.measurements_complete = totals.logical_bytes.is_some()
        && totals.allocated_bytes.is_some()
        && identity_supported()
        && result.issues.is_empty();
    // Artifact exclusion alone cannot establish coherence of native helpers,
    // startup ownership and recovery state. Keep this distinction explicit.
    result
        .issues
        .push("worker_and_recovery_coherence_unverified".into());
    totals.observation_complete = false;
    if scan.limited || after.limited {
        totals.logical_bytes = None;
        totals.allocated_bytes = None;
        totals.measurements_complete = false;
    }
    result.totals = totals;
    result.status = if busy {
        InventoryStatus::Busy
    } else {
        InventoryStatus::Partial
    };
    result.issues.sort();
    result.issues.dedup();
    drop(locks);
    result
}
fn identity_supported() -> bool {
    cfg!(unix)
}
enum LeaseObservation {
    InUse,
    Available,
    Unknown,
}
fn lease_observation(path: &Path) -> LeaseObservation {
    if !real_path(path) {
        return LeaseObservation::Unknown;
    }
    let Ok(before) = fs::symlink_metadata(path) else {
        return LeaseObservation::Unknown;
    };
    if !before.is_file() {
        return LeaseObservation::Unknown;
    }
    let Ok(file) = File::open(path) else {
        return LeaseObservation::Unknown;
    };
    if file.metadata().ok().as_ref().map(stamp) != Some(stamp(&before)) {
        return LeaseObservation::Unknown;
    }
    match FileExt::try_lock_exclusive(&file) {
        Ok(()) => {
            if !real_path(path)
                || fs::symlink_metadata(path).ok().as_ref().map(stamp) != Some(stamp(&before))
            {
                LeaseObservation::Unknown
            } else {
                LeaseObservation::Available
            }
        }
        Err(e)
            if e.kind() == std::io::ErrorKind::WouldBlock
                || e.raw_os_error() == fs2::lock_contended_error().raw_os_error() =>
        {
            LeaseObservation::InUse
        }
        Err(_) => LeaseObservation::Unknown,
    }
}
fn existing_shared_lock(path: &Path) -> std::io::Result<File> {
    if !real_path(path) {
        return Err(std::io::Error::new(
            std::io::ErrorKind::NotFound,
            "missing_or_symlinked_lock",
        ));
    }
    let before = fs::symlink_metadata(path)?;
    if !before.is_file() {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            "non_file_lock",
        ));
    }
    let file = File::open(path)?;
    FileExt::try_lock_shared(&file)?;
    if stamp(&before) != stamp(&file.metadata()?)
        || !real_path(path)
        || stamp(&before) != stamp(&fs::symlink_metadata(path)?)
    {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            "lock_identity_changed",
        ));
    }
    Ok(file)
}
#[cfg(unix)]
fn ambiguous_file_identity(metadata: &Metadata) -> bool {
    use std::os::unix::fs::MetadataExt;
    metadata.is_file() && metadata.nlink() != 1
}
#[cfg(not(unix))]
fn ambiguous_file_identity(_: &Metadata) -> bool {
    false
}
fn valid_key(key: &str) -> bool {
    key.len() == 64
        && key
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}
fn classify<'a>(
    path: &Path,
    storage: &Path,
    active: Option<&str>,
    keys: &BTreeSet<String>,
    state: &Path,
    direct: bool,
    direct_paths: &[PathBuf],
) -> (InventoryCategory, Disposition, &'a str) {
    use Disposition::*;
    use InventoryCategory::*;
    if path.starts_with(state.join("native-staging")) {
        return (LegacyStaging, Deferred, "legacy_quiescence_required");
    }
    if direct
        && direct_paths
            .iter()
            .any(|p| path == p || path.starts_with(p))
    {
        return (
            RetiredDirect,
            Deferred,
            "direct_destination_ownership_and_legacy_quiescence_required",
        );
    }
    if let Some(relative) = observed_relative(path, storage) {
        let parts: Vec<_> = relative.iter().map(|p| p.to_string_lossy()).collect();
        match parts.first().map(|s| s.as_ref()) {
            Some("generations") if parts.len() >= 2 => {
                if active.is_some_and(|id| parts[1] == format!("gen-{id}")) {
                    return (ActiveGraph, Retain, "active_generation");
                }
                return (
                    LeasedGeneration,
                    Deferred,
                    "generation_lease_and_recovery_authority_required",
                );
            }
            Some("runs") if parts.len() >= 2 => {
                return (LiveRun, Deferred, "run_execution_or_recovery_may_be_live")
            }
            Some("phases") => return (RecoveryEvidence, Retain, "phase_containment_evidence"),
            Some("artifacts") if parts.len() >= 2 => {
                if parts
                    .iter()
                    .skip(1)
                    .any(|s| s.starts_with(".tmp-") || s.starts_with(".replaced-"))
                {
                    return (
                        ArtifactTemporary,
                        Deferred,
                        "artifact_producer_or_replacement_recovery_required",
                    );
                }
                if parts.len() >= 3 && valid_key(&parts[2]) && parts[1] == parts[2][..2] {
                    if keys.contains(parts[2].as_ref()) {
                        return (ActiveCache, Retain, "active_manifest_artifact_key");
                    }
                    return (
                        ActiveCache,
                        Deferred,
                        "unreferenced_key_run_recovery_and_root_ownership_required",
                    );
                }
            }
            Some(name)
                if parts.len() == 1
                    && (name.ends_with(".lock")
                        || matches!(name, "active.json" | "coordinator.json")) =>
            {
                return (Coordination, Retain, "stable_coordination_metadata")
            }
            Some("worker.json") => {
                return (RecoveryEvidence, Retain, "worker_containment_evidence")
            }
            _ => (),
        }
    }
    if path.file_name().is_some_and(|n| {
        let n = n.to_string_lossy();
        n.contains("journal")
            || n.contains("cleanup-barrier")
            || n.starts_with(".direct-worker")
            || n.starts_with(".direct-workers")
    }) {
        return (RecoveryEvidence, Retain, "unresolved_recovery_evidence");
    }
    if path.extension().is_some_and(|e| e == "lock") {
        return (Coordination, Retain, "stable_lock_inode");
    }
    (
        InventoryCategory::Unknown,
        Disposition::Unknown,
        "unrecognized_state_retained",
    )
}
