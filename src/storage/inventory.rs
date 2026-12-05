//! Read-only, advisory observations. An inventory never grants deletion authority.
#[cfg(test)]
use super::layout::generation::validate_generation_id;
use super::layout::{direct::DirectLayout, sidecars::direct_bundle_paths};
#[cfg(test)]
use fs2::FileExt;
use serde::{Deserialize, Serialize};
#[cfg(test)]
use std::collections::{BTreeMap, BTreeSet};
#[cfg(test)]
use std::fs::File;
use std::fs::{self, Metadata};
use std::path::{Component, Path, PathBuf};
#[cfg(test)]
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub(crate) struct MaintenanceTarget {
    pub repository_root: PathBuf,
    pub state_root: PathBuf,
    pub storage_root: Option<PathBuf>,
    pub direct_pair: Option<DirectPair>,
    #[serde(default)]
    pub config_path: Option<PathBuf>,
}
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub(crate) struct DirectPair {
    pub database: PathBuf,
    pub manifest: PathBuf,
}
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
#[cfg(test)]
pub(crate) enum InventoryStatus {
    Complete,
    Partial,
    Busy,
    Missing,
    Invalid,
}
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
#[cfg(test)]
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
#[cfg(test)]
pub(crate) enum Disposition {
    Retain,
    PotentialReclamation,
    Deferred,
    Unknown,
}
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[cfg(test)]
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
#[cfg(test)]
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
#[cfg(test)]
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
#[cfg(test)]
struct DetailedAccount {
    _reservation: super::maintenance_budget::MemoryReservation,
}
#[cfg(test)]
impl std::fmt::Debug for DetailedAccount {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str("DetailedAccount")
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg(test)]
struct Stamp {
    len: u64,
    modified: Option<SystemTime>,
    identity: Option<(u64, u64)>,
    changed: Option<(i64, i64)>,
    kind: u8,
}
#[cfg(test)]
fn stamp(m: &Metadata) -> Stamp {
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
#[cfg(test)]
fn changed(m: &Metadata) -> Option<(i64, i64)> {
    use std::os::unix::fs::MetadataExt;
    Some((m.ctime(), m.ctime_nsec()))
}
#[cfg(not(unix))]
#[cfg(test)]
fn changed(_: &Metadata) -> Option<(i64, i64)> {
    None
}
#[cfg(unix)]
fn identity(m: &Metadata) -> Option<(u64, u64)> {
    use std::os::unix::fs::MetadataExt;
    Some((m.dev(), m.ino()))
}
#[cfg(not(unix))]
fn identity(_: &Metadata) -> Option<(u64, u64)> {
    None
}
#[cfg(unix)]
fn allocation(m: &Metadata) -> Option<u64> {
    use std::os::unix::fs::MetadataExt;
    m.blocks().checked_mul(512)
}
#[cfg(not(unix))]
fn allocation(_: &Metadata) -> Option<u64> {
    None
}

// Check every existing component: leaf checks alone allow symlinked ancestors.
pub(crate) fn real_path(path: &Path) -> bool {
    real_path_with_metadata(path, |path| fs::symlink_metadata(path))
}

// Windows UNC prefixes require lookahead in the same iterator.
#[allow(clippy::while_let_on_iterator)]
fn real_path_with_metadata(
    path: &Path,
    mut metadata: impl FnMut(&Path) -> std::io::Result<Metadata>,
) -> bool {
    if !path.is_absolute() {
        return false;
    }
    let mut prefix = PathBuf::new();
    let mut components = path.components().peekable();
    while let Some(component) = components.next() {
        match component {
            Component::Prefix(value) => {
                #[cfg(windows)]
                let unc_root = match value.kind() {
                    std::path::Prefix::Disk(_) | std::path::Prefix::VerbatimDisk(_) => false,
                    std::path::Prefix::UNC(server, share)
                    | std::path::Prefix::VerbatimUNC(server, share)
                        if !server.is_empty() && !share.is_empty() =>
                    {
                        true
                    }
                    _ => return false,
                };
                #[cfg(not(windows))]
                let _ = value;
                // Preserve the original spelling. A disk prefix needs RootDir
                // before it can be probed, whereas a complete verbatim UNC root
                // can consist solely of Prefix when its trailing slash is absent.
                prefix.push(component);
                #[cfg(windows)]
                if components.peek().is_none() {
                    return unc_root
                        && metadata(&prefix)
                            .is_ok_and(|m| m.is_dir() && !m.file_type().is_symlink());
                }
                continue;
            }
            Component::CurDir => continue,
            Component::ParentDir => {
                if !metadata(&prefix).is_ok_and(|m| m.is_dir()) || !prefix.pop() {
                    return false;
                }
            }
            _ => prefix.push(component),
        }
        match metadata(&prefix) {
            Ok(m) if !m.file_type().is_symlink() => (),
            _ => return false,
        }
    }
    true
}
#[cfg(test)]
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

#[cfg(test)]
fn read_json(path: &Path) -> Option<serde_json::Value> {
    read_observed(path)
}
#[derive(Deserialize)]
#[cfg(test)]
struct ManifestKeyView {
    files: BTreeMap<String, ArtifactKeyView>,
}
#[derive(Deserialize)]
#[cfg(test)]
struct ArtifactKeyView {
    #[serde(default)]
    artifact_key: Option<String>,
}
#[cfg(test)]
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
#[cfg(test)]
pub(crate) struct ObservedBinding {
    pub(crate) storage: PathBuf,
    pub(crate) current_direct: Option<DirectPair>,
    config: Option<serde_json::Value>,
}
pub(crate) fn default_direct(target: &MaintenanceTarget) -> DirectPair {
    DirectPair {
        database: target.state_root.join(format!(
            "{}_graph.ldb",
            repository_name(&target.repository_root)
        )),
        manifest: target.state_root.join("manifest.json"),
    }
}
pub(crate) fn same_physical_path(a: &Path, b: &Path) -> bool {
    match (fs::symlink_metadata(a), fs::symlink_metadata(b)) {
        (Ok(a), Ok(b)) if identity(&a).is_some() => identity(&a) == identity(&b),
        _ => match (fs::canonicalize(a), fs::canonicalize(b)) {
            (Ok(a), Ok(b)) => a == b,
            _ => a == b,
        },
    }
}
fn physically_within(path: &Path, root: &Path) -> bool {
    path.ancestors()
        .any(|ancestor| same_physical_path(ancestor, root))
}
#[cfg(test)]
fn reconcile_observation_roots(mut roots: Vec<PathBuf>) -> Vec<PathBuf> {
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
fn managed_direct_roles_overlap(
    storage: &Path,
    direct_paths: &[PathBuf],
    artifacts: &Path,
) -> bool {
    direct_paths
        .iter()
        .map(PathBuf::as_path)
        .chain(std::iter::once(artifacts))
        .filter(|path| real_path(path))
        .any(|path| physically_within(path, storage) || physically_within(storage, path))
}
#[cfg(test)]
pub(crate) fn bound_roles_overlap(target: &MaintenanceTarget, binding: &ObservedBinding) -> bool {
    bound_roles_overlap_paths(target, &binding.storage, binding.current_direct.as_ref())
}
pub(crate) fn bound_roles_overlap_paths(
    target: &MaintenanceTarget,
    storage: &Path,
    selected: Option<&DirectPair>,
) -> bool {
    let default = default_direct(target);
    let direct = selected.unwrap_or(&default);
    let mut paths = direct_bundle_paths(&direct.database);
    paths.push(direct.manifest.clone());
    real_path(storage)
        && managed_direct_roles_overlap(
            storage,
            &paths,
            &DirectLayout::new(&direct.database, &direct.manifest).artifact_root_path(),
        )
}
#[cfg(test)]
fn observed_relative(path: &Path, root: &Path) -> Option<PathBuf> {
    if let Ok(relative) = path.strip_prefix(root) {
        return Some(relative.to_owned());
    }
    path.ancestors()
        .find(|ancestor| same_physical_path(ancestor, root))
        .and_then(|ancestor| path.strip_prefix(ancestor).ok())
        .map(Path::to_owned)
}
#[cfg(test)]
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
#[cfg(test)]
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
#[cfg(test)]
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
#[cfg(test)]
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

#[cfg(test)]
struct Scan {
    entries: Vec<InventoryEntry>,
    stamps: BTreeMap<PathBuf, Stamp>,
    duplicates: u64,
    issues: Vec<String>,
    retained_bytes: usize,
    limited: bool,
    memory: super::maintenance_budget::CleanupMemory,
}
#[cfg(test)]
impl Scan {
    fn new(memory: &super::maintenance_budget::CleanupMemory) -> Self {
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
    fn walk(&mut self, path: &Path) {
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

#[cfg(test)]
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
#[cfg(test)]
pub(crate) fn inspect_storage(target: &MaintenanceTarget) -> StorageInventory {
    inspect_with_hook(target, || {})
}
#[cfg(test)]
fn inspect_with_hook(target: &MaintenanceTarget, between_scans: impl FnOnce()) -> StorageInventory {
    let memory = super::maintenance_budget::CleanupMemory::new(8 * 1024 * 1024).ok();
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
    let layout = DirectLayout::new(&direct.database, &direct.manifest);
    let mut direct_paths = direct_bundle_paths(&direct.database);
    direct_paths.push(direct.manifest.clone());
    let direct_artifacts = layout.artifact_root_path();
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
                    busy |= super::locks::is_lock_contended(&e);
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
        match super::maintenance_ownership::observe_artifact_cohort(&root) {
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
#[cfg(test)]
fn identity_supported() -> bool {
    cfg!(unix)
}
#[cfg(test)]
enum LeaseObservation {
    InUse,
    Available,
    Unknown,
}
#[cfg(test)]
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
#[cfg(test)]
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
#[cfg(test)]
fn ambiguous_file_identity(metadata: &Metadata) -> bool {
    use std::os::unix::fs::MetadataExt;
    metadata.is_file() && metadata.nlink() != 1
}
#[cfg(not(unix))]
#[cfg(test)]
fn ambiguous_file_identity(_: &Metadata) -> bool {
    false
}
fn repository_name(root: &Path) -> String {
    let normalized: String = root
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("repository")
        .chars()
        .map(|c| {
            if c.is_alphanumeric() || c == '-' || c == '_' {
                c
            } else {
                '_'
            }
        })
        .collect();
    let trimmed = normalized.trim_matches(['.', '_', '-']);
    if trimmed.is_empty() {
        "repository".into()
    } else {
        trimmed.into()
    }
}
#[cfg(test)]
fn valid_key(key: &str) -> bool {
    key.len() == 64
        && key
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}
#[cfg(test)]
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

/// The common noncreating physical visitor. It retains no entries or paths
/// beyond its charged path/scratch buffers, and never follows a symlink.
mod physical {
    use super::super::locks::{file_identity, path_identity, FileIdentity, RootedDirectory};
    use super::super::maintenance_budget::{CleanupMemory, ReservedBytes, ResourceLimit};
    use std::fs::{self, Metadata};
    use std::io;
    use std::path::Path;
    pub(super) const MAX_DEPTH: usize = 64;
    const PATH_BYTES: usize = 65536;
    #[derive(Clone, Copy)]
    pub(super) enum Problem {
        Io(io::ErrorKind),
        Limit,
        Cancelled,
    }
    impl From<io::Error> for Problem {
        fn from(error: io::Error) -> Self {
            Self::Io(error.kind())
        }
    }
    impl From<ResourceLimit> for Problem {
        fn from(_: ResourceLimit) -> Self {
            Self::Limit
        }
    }
    pub(super) struct Entry<'a> {
        #[cfg(test)]
        pub path: &'a Path,
        pub name: &'a [u8],
        pub depth: usize,
        pub metadata: Option<&'a Metadata>,
        pub identity: Option<FileIdentity>,
    }
    struct Visitor<'a, 'b> {
        memory: &'a CleanupMemory,
        cancel: &'a dyn Fn() -> bool,
        path: ReservedBytes,
        len: usize,
        emit: &'b mut dyn FnMut(Entry<'_>) -> Result<bool, Problem>,
    }
    impl Visitor<'_, '_> {
        fn path(&self) -> &Path {
            // SAFETY: roots and names originate in OsStr::as_encoded_bytes on
            // this platform. Separators preserve their encoding boundaries.
            Path::new(unsafe {
                std::ffi::OsStr::from_encoded_bytes_unchecked(&self.path.as_slice()[..self.len])
            })
        }
        fn push(&mut self, name: &[u8]) -> Result<usize, Problem> {
            let before = self.len;
            let separator = usize::from(
                !self.path.as_slice()[..before]
                    .last()
                    .is_some_and(|byte| std::path::is_separator(char::from(*byte))),
            );
            let end = before
                .checked_add(separator)
                .and_then(|n| n.checked_add(name.len()))
                .ok_or(Problem::Limit)?;
            if end > self.path.as_slice().len() {
                return Err(Problem::Limit);
            }
            if separator != 0 {
                self.path.as_mut_slice()[before] = std::path::MAIN_SEPARATOR as u8;
            }
            self.path.as_mut_slice()[before + separator..end].copy_from_slice(name);
            self.len = end;
            Ok(before)
        }
        fn emit(
            &mut self,
            name: &[u8],
            depth: usize,
            metadata: Option<&Metadata>,
            identity: Option<FileIdentity>,
        ) -> Result<bool, Problem> {
            // The detailed reference adapter borrows the same physical path;
            // shipping measurement consumes only fixed per-entry facts.
            (self.emit)(Entry {
                #[cfg(test)]
                path: Path::new(unsafe {
                    std::ffi::OsStr::from_encoded_bytes_unchecked(&self.path.as_slice()[..self.len])
                }),
                name,
                depth,
                metadata,
                identity,
            })
        }
        fn unknown(&mut self, name: &[u8], depth: usize) -> Result<(), Problem> {
            let metadata = fs::symlink_metadata(self.path()).ok();
            self.emit(name, depth, metadata.as_ref(), None)?;
            Ok(())
        }
        fn directory(
            &mut self,
            directory: RootedDirectory,
            name: &[u8],
            depth: usize,
        ) -> Result<(), Problem> {
            if (self.cancel)() {
                return Err(Problem::Cancelled);
            }
            if depth >= MAX_DEPTH {
                return Err(Problem::Limit);
            }
            let metadata = directory.metadata()?;
            if !self.emit(name, depth, Some(&metadata), Some(directory.identity()))? {
                return Ok(());
            }
            let mut scratch = self.memory.reserve(4096)?.bytes(4096)?;
            let scratch: &mut [u8; 4096] = scratch
                .as_mut_slice()
                .try_into()
                .expect("fixed directory scratch");
            let mut failure = None;
            let result = directory.visit_entries(scratch, &mut |name| {
                let result = (|| -> Result<(), Problem> {
                    if (self.cancel)() {
                        return Err(Problem::Cancelled);
                    }
                    let before = self.push(name)?;
                    let result = match directory.open_directory_readonly(name) {
                        Ok(child) => self.directory(child, name, depth + 1),
                        Err(_) => match directory.open_readonly_file(name) {
                            Ok(file) => {
                                let metadata = file.metadata()?;
                                let identity = file_identity(&file).ok();
                                self.emit(name, depth + 1, Some(&metadata), identity)
                                    .map(|_| ())
                            }
                            Err(_) => self.unknown(name, depth + 1),
                        },
                    };
                    self.len = before;
                    result
                })();
                if let Err(error) = result {
                    failure = Some(error);
                    return Err(io::ErrorKind::Interrupted.into());
                }
                Ok(())
            });
            if let Some(error) = failure {
                return Err(error);
            }
            result.map_err(Problem::from)
        }
    }
    pub(super) fn rooted(
        path: &Path,
        directory: RootedDirectory,
        memory: &CleanupMemory,
        cancel: &dyn Fn() -> bool,
        emit: &mut dyn FnMut(Entry<'_>) -> Result<bool, Problem>,
    ) -> Result<(), Problem> {
        let mut bytes = memory.reserve(PATH_BYTES)?.bytes(PATH_BYTES)?;
        let root = path.as_os_str().as_encoded_bytes();
        if root.len() > PATH_BYTES {
            return Err(Problem::Limit);
        }
        bytes.as_mut_slice()[..root.len()].copy_from_slice(root);
        let mut visitor = Visitor {
            memory,
            cancel,
            path: bytes,
            len: root.len(),
            emit,
        };
        visitor.directory(directory, b"", 0)
    }
    pub(super) fn path(
        path: &Path,
        memory: &CleanupMemory,
        emit: &mut dyn FnMut(Entry<'_>) -> Result<bool, Problem>,
    ) -> Result<(), Problem> {
        let metadata = fs::symlink_metadata(path).ok();
        if !super::real_path(path)
            || metadata
                .as_ref()
                .is_none_or(|m| !m.is_dir() && !m.is_file())
        {
            emit(Entry {
                #[cfg(test)]
                path,
                name: b"",
                depth: 0,
                metadata: metadata.as_ref(),
                identity: None,
            })?;
            return Ok(());
        }
        if metadata.as_ref().is_some_and(Metadata::is_dir) {
            let identity =
                path_identity(path).map_err(|_| Problem::Io(io::ErrorKind::InvalidData))?;
            rooted(
                path,
                RootedDirectory::open_readonly_root(path, identity)?,
                memory,
                &|| false,
                emit,
            )
        } else {
            let opened = path.parent().and_then(|parent| {
                let root = RootedDirectory::open_readonly_root(parent, path_identity(parent).ok()?)
                    .ok()?;
                let file = root
                    .open_readonly_file(path.file_name()?.as_encoded_bytes())
                    .ok()?;
                Some((file_identity(&file).ok()?, file.metadata().ok()?))
            });
            let (identity, actual) = match opened {
                Some((identity, metadata)) => (Some(identity), Some(metadata)),
                None => (None, metadata),
            };
            emit(Entry {
                #[cfg(test)]
                path,
                name: path
                    .file_name()
                    .map_or(b"".as_slice(), |n| n.as_encoded_bytes()),
                depth: 0,
                metadata: actual.as_ref(),
                identity,
            })?;
            if identity.is_some() && path_identity(path).ok() != identity {
                return Err(Problem::Io(io::ErrorKind::InvalidData));
            }
            Ok(())
        }
    }
}

/// Bounded advisory measurements consume the same physical entry visitor as
/// detailed inventory, while retaining only fixed aggregate counters.
pub(crate) mod measurement {
    use super::super::locks::{path_identity, RootedDirectory};
    use super::super::maintenance_budget::ReservedBytes;
    use super::super::maintenance_budget::{CleanupMemory, ResourceLimit};
    use super::super::maintenance_json::{MaintenanceJsonReader, TokenKind};
    use super::MaintenanceTarget;
    use sha2::{Digest, Sha256};
    use std::fs::{File, Metadata};
    use std::io::{self, Read};
    use std::path::Path;

    const SLOTS: usize = 4096;
    const ID_SLOT: usize = 17;
    const KEY_SLOT: usize = 65;
    const MAX_DEPTH: usize = super::physical::MAX_DEPTH;
    const ACTIVE_GRAPH: usize = 0;
    const ACTIVE_CACHE: usize = 1;
    const LEASED_GENERATION: usize = 2;
    const LIVE_RUN: usize = 3;
    const RECOVERY: usize = 4;
    const TEMPORARY: usize = 5;
    const LEGACY: usize = 6;
    const COORDINATION: usize = 8;
    const UNKNOWN: usize = 9;
    #[derive(Clone, Copy, Default)]
    pub(crate) struct Bucket {
        pub logical: Option<u64>,
        pub allocated: Option<u64>,
        seen: bool,
    }
    #[derive(Clone, Copy)]
    pub(crate) struct Measurement {
        pub total: Bucket,
        pub retained: Bucket,
        pub deferred: Bucket,
        pub unknown: Bucket,
        pub categories: [Bucket; 10],
        pub complete: bool,
        pub references_complete: bool,
        pub resource_limited: bool,
        pub allocation_unknown: bool,
        pub unknown_entries: bool,
    }
    impl Default for Measurement {
        fn default() -> Self {
            Self {
                total: Bucket::default(),
                retained: Bucket::default(),
                deferred: Bucket::default(),
                unknown: Bucket::default(),
                categories: [Bucket::default(); 10],
                complete: true,
                references_complete: false,
                resource_limited: false,
                allocation_unknown: false,
                unknown_entries: false,
            }
        }
    }
    #[derive(Clone, Copy)]
    enum Role {
        State,
        Managed,
        Generations,
        ActiveGraph,
        Artifacts,
        ArtifactShard([u8; 2]),
        Artifact { active: bool },
        Temporary,
        Run,
        Phase,
        Coordination,
        Legacy,
        OtherGeneration,
    }
    struct Walker<'a> {
        memory: &'a CleanupMemory,
        cancel: &'a dyn Fn() -> bool,
        ids: ReservedBytes,
        keys: ReservedBytes,
        measurement: Measurement,
        unknown_sizes: bool,
        active: [u8; 132],
        active_len: usize,
        storage_name: Option<&'a [u8]>,
        direct_artifacts: Option<&'a [u8]>,
        direct_db: Option<&'a [u8]>,
        direct_manifest: Option<&'a [u8]>,
    }
    fn add(bucket: &mut Bucket, logical: u64, allocated: Option<u64>) {
        if !bucket.seen {
            bucket.logical = Some(logical);
            bucket.allocated = allocated;
            bucket.seen = true;
        } else {
            bucket.logical = bucket.logical.and_then(|total| total.checked_add(logical));
            bucket.allocated = bucket
                .allocated
                .zip(allocated)
                .and_then(|(total, value)| total.checked_add(value));
        }
    }
    fn index(bytes: &[u8]) -> usize {
        let mut hash = 14695981039346656037u64;
        for byte in bytes {
            hash = (hash ^ u64::from(*byte)).wrapping_mul(1099511628211);
        }
        hash as usize % SLOTS
    }
    impl Walker<'_> {
        fn remember(&mut self, identity: super::super::locks::FileIdentity) -> bool {
            let (volume, inode) = identity.fixed_words();
            let mut key = [0u8; 16];
            key[..8].copy_from_slice(&volume.to_le_bytes());
            key[8..].copy_from_slice(&inode.to_le_bytes());
            let start = index(&key);
            for offset in 0..SLOTS {
                let slot = (start + offset) % SLOTS * ID_SLOT;
                let bytes = &mut self.ids.as_mut_slice()[slot..slot + ID_SLOT];
                if bytes[0] == 0 {
                    bytes[0] = 1;
                    bytes[1..].copy_from_slice(&key);
                    return true;
                }
                if bytes[1..] == key {
                    return false;
                }
            }
            self.measurement.complete = false;
            self.unknown_sizes = true;
            self.measurement.resource_limited = true;
            false
        }
        fn key(&mut self, key: &[u8], insert: bool) -> bool {
            if key.len() != 64 || !key.iter().all(u8::is_ascii_hexdigit) {
                return false;
            }
            let start = index(key);
            for offset in 0..SLOTS {
                let slot = (start + offset) % SLOTS * KEY_SLOT;
                let bytes = &mut self.keys.as_mut_slice()[slot..slot + KEY_SLOT];
                if bytes[0] == 0 {
                    if insert {
                        bytes[0] = 1;
                        bytes[1..].copy_from_slice(key);
                    }
                    return insert;
                }
                if bytes[1..] == *key {
                    return true;
                }
            }
            if insert {
                self.measurement.references_complete = false;
                self.measurement.resource_limited = true;
            }
            false
        }
        fn account(&mut self, metadata: &Metadata, category: usize, disposition: usize) {
            if category == UNKNOWN {
                self.measurement.complete = false;
                self.measurement.unknown_entries = true;
            }
            let allocation = super::allocation(metadata);
            if allocation.is_none() {
                self.measurement.complete = false;
                self.measurement.allocation_unknown = true;
            }
            add(&mut self.measurement.total, metadata.len(), allocation);
            add(
                &mut self.measurement.categories[category],
                metadata.len(),
                allocation,
            );
            match disposition {
                0 => add(&mut self.measurement.retained, metadata.len(), allocation),
                1 => add(&mut self.measurement.deferred, metadata.len(), allocation),
                _ => add(&mut self.measurement.unknown, metadata.len(), allocation),
            }
        }
        fn file_role(&self, role: Role, name: &[u8]) -> (usize, usize) {
            if !name.is_empty()
                && (name.ends_with(b".lock")
                    || matches!(name, b".use-cohort.json" | b".reference.epoch"))
            {
                return (COORDINATION, 0);
            }
            if matches!(role, Role::State)
                && self.direct_db.is_some_and(|base| {
                    name == base
                        || (name.starts_with(base)
                            && name.get(base.len()) == Some(&b'.')
                            && super::super::layout::sidecars::DIRECT_DB_SIDECAR_SUFFIXES
                                .iter()
                                .any(|suffix| {
                                    name.get(base.len() + 1..) == Some(suffix.as_bytes())
                                }))
                })
            {
                return (ACTIVE_GRAPH, 0);
            }
            match role {
                Role::State
                | Role::Managed
                | Role::Generations
                | Role::Artifacts
                | Role::ArtifactShard(_)
                    if name.is_empty() =>
                {
                    (COORDINATION, 0)
                }
                Role::ActiveGraph => (ACTIVE_GRAPH, 0),
                Role::Artifact { active: true } => (ACTIVE_CACHE, 0),
                Role::Artifact { active: false } => (UNKNOWN, 2),
                Role::Temporary => (TEMPORARY, 1),
                Role::Run => (LIVE_RUN, 1),
                Role::Phase => (RECOVERY, 0),
                Role::Coordination => (COORDINATION, 0),
                Role::Legacy => (LEGACY, 1),
                Role::OtherGeneration => (LEASED_GENERATION, 1),
                Role::State
                    if Some(name) == self.direct_db || Some(name) == self.direct_manifest =>
                {
                    (ACTIVE_GRAPH, 0)
                }
                Role::State | Role::Managed | Role::Artifacts
                    if matches!(
                        name,
                        b"writer.lock"
                            | b"state.lock"
                            | b"use.lock"
                            | b"lease.lock"
                            | b"config.json"
                            | b"active.json"
                            | b"coordinator.lock"
                            | b"coordinator.json"
                    ) || name.starts_with(b".reference-")
                        || name.starts_with(b".publication.") =>
                {
                    (COORDINATION, 0)
                }
                _ => (UNKNOWN, 2),
            }
        }
        fn child_role(&mut self, role: Role, name: &[u8]) -> Option<Role> {
            match role {
                Role::State | Role::Managed | Role::Artifacts if name == b".legacy-coverage" => {
                    Some(Role::Coordination)
                }
                Role::State if Some(name) == self.storage_name => Some(Role::Managed),
                Role::State if Some(name) == self.direct_artifacts => Some(Role::Artifacts),
                Role::State if matches!(name, b"native-staging" | b"snapshots") => {
                    Some(Role::Legacy)
                }
                Role::State if name == b"direct-runs" => Some(Role::Run),
                Role::Managed if name == b"generations" => Some(Role::Generations),
                Role::Managed if name == b"artifacts" => Some(Role::Artifacts),
                Role::Managed if name == b"runs" => Some(Role::Run),
                Role::Managed if name == b"phases" => Some(Role::Phase),
                Role::Generations if name == &self.active[..self.active_len] => {
                    Some(Role::ActiveGraph)
                }
                Role::Generations if name.starts_with(b"gen-") => Some(Role::OtherGeneration),
                Role::Artifacts if name.len() == 2 && name.iter().all(u8::is_ascii_hexdigit) => {
                    Some(Role::ArtifactShard([name[0], name[1]]))
                }
                Role::Artifacts | Role::ArtifactShard(_)
                    if name.starts_with(b".tmp-") || name.starts_with(b".replaced-") =>
                {
                    Some(Role::Temporary)
                }
                Role::ArtifactShard(prefix)
                    if name.len() == 64
                        && name[..2] == prefix
                        && name.iter().all(u8::is_ascii_hexdigit) =>
                {
                    Some(Role::Artifact {
                        active: self.measurement.references_complete && self.key(name, false),
                    })
                }
                Role::Run
                    if name.starts_with(b"run-")
                        || matches!(name, b"candidate" | b"staging" | b"workers") =>
                {
                    Some(Role::Run)
                }
                Role::Phase => Some(Role::Phase),
                // Unknown nested directories are observed as incomplete; a
                // program-looking parent is not proof that their contents are
                // in the registered observation scope.
                Role::Legacy
                | Role::Temporary
                | Role::ActiveGraph
                | Role::OtherGeneration
                | Role::Artifact { .. } => None,
                _ => None,
            }
        }
        fn walk(&mut self, directory: RootedDirectory, role: Role, path: &Path) -> io::Result<()> {
            let mut roles = [None; MAX_DEPTH];
            let memory = self.memory.clone();
            let cancel = self.cancel;
            let result = super::physical::rooted(path, directory, &memory, cancel, &mut |entry| {
                let Some(metadata) = entry.metadata else {
                    self.measurement.complete = false;
                    self.unknown_sizes = true;
                    return Ok(false);
                };
                let Some(identity) = entry.identity else {
                    self.measurement.complete = false;
                    self.unknown_sizes = true;
                    return Ok(false);
                };
                if metadata.is_dir() {
                    let selected = if entry.depth == 0 {
                        Some(role)
                    } else {
                        roles[entry.depth - 1]
                            .and_then(|parent| self.child_role(parent, entry.name))
                    };
                    let Some(selected) = selected else {
                        self.measurement.complete = false;
                        self.unknown_sizes = true;
                        return Ok(false);
                    };
                    if !self.remember(identity) {
                        return Ok(false);
                    }
                    roles[entry.depth] = Some(selected);
                    let (category, disposition) = self.file_role(selected, b"");
                    self.account(metadata, category, disposition);
                    Ok(true)
                } else if metadata.is_file() {
                    if self.remember(identity) {
                        let parent = if entry.depth == 0 {
                            role
                        } else {
                            roles[entry.depth - 1].ok_or(super::physical::Problem::Limit)?
                        };
                        let (category, disposition) = self.file_role(parent, entry.name);
                        self.account(metadata, category, disposition);
                    }
                    Ok(false)
                } else {
                    self.measurement.complete = false;
                    self.unknown_sizes = true;
                    Ok(false)
                }
            });
            match result {
                Ok(()) => Ok(()),
                Err(super::physical::Problem::Limit) => {
                    self.measurement.resource_limited = true;
                    self.unknown_sizes = true;
                    Err(io::ErrorKind::OutOfMemory.into())
                }
                Err(super::physical::Problem::Cancelled) => {
                    self.unknown_sizes = true;
                    Err(io::ErrorKind::Interrupted.into())
                }
                Err(super::physical::Problem::Io(kind)) => {
                    self.unknown_sizes = true;
                    Err(kind.into())
                }
            }
        }
        fn file(&mut self, path: &Path) -> io::Result<()> {
            match std::fs::symlink_metadata(path) {
                Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(()),
                Err(error) => return Err(error),
                Ok(_) => {}
            }
            let memory = self.memory.clone();
            super::physical::path(path, &memory, &mut |entry| {
                match (entry.metadata, entry.identity) {
                    (Some(metadata), Some(identity)) if metadata.is_file() => {
                        if self.remember(identity) {
                            self.account(metadata, ACTIVE_GRAPH, 0);
                        }
                    }
                    _ => {
                        self.measurement.complete = false;
                        self.unknown_sizes = true;
                    }
                }
                Ok(false)
            })
            .map_err(|problem| match problem {
                super::physical::Problem::Io(kind) => kind.into(),
                super::physical::Problem::Limit => io::ErrorKind::OutOfMemory.into(),
                super::physical::Problem::Cancelled => io::ErrorKind::Interrupted.into(),
            })
        }
        fn scan_references(&mut self, file: File) -> io::Result<()> {
            let source = file.try_clone()?;
            fn read_at(file: &File, offset: u64, output: &mut [u8]) -> io::Result<usize> {
                #[cfg(unix)]
                {
                    use std::os::unix::fs::FileExt;
                    file.read_at(output, offset)
                }
                #[cfg(windows)]
                {
                    use std::os::windows::fs::FileExt;
                    file.seek_read(output, offset)
                }
                #[cfg(not(any(unix, windows)))]
                {
                    let _ = (file, offset, output);
                    Err(io::ErrorKind::Unsupported.into())
                }
            }
            let mut reader = MaintenanceJsonReader::new(file, self.memory)
                .map_err(|_| io::ErrorKind::InvalidData)?;
            let files_hash: [u8; 32] = Sha256::digest(b"files").into();
            let key_hash: [u8; 32] = Sha256::digest(b"artifact_key").into();
            let mut depth = 0usize;
            let mut files = false;
            let mut want_files = false;
            let mut want_key = false;
            let schema_hash: [u8; 32] = Sha256::digest(b"schema_version").into();
            let mut want_schema = false;
            let mut schema_valid = false;
            let mut saw_files = false;
            let mut entry_key_seen = false;
            self.measurement.references_complete = true;
            while let Some(token) = reader
                .next_token()
                .map_err(|_| io::ErrorKind::InvalidData)?
            {
                if (self.cancel)() {
                    return Err(io::ErrorKind::Interrupted.into());
                }
                match token.kind {
                    TokenKind::ObjectStart | TokenKind::ArrayStart => {
                        depth += 1;
                        if want_files && depth == 2 {
                            files = true;
                            if saw_files {
                                self.measurement.references_complete = false;
                            }
                            saw_files = true;
                        }
                        if files && depth == 3 {
                            entry_key_seen = false;
                        }
                        want_files = false;
                        want_schema = false;
                    }
                    TokenKind::ObjectEnd | TokenKind::ArrayEnd => {
                        if files && depth == 2 {
                            files = false;
                        }
                        depth = depth.saturating_sub(1);
                    }
                    TokenKind::String {
                        key: true,
                        decoded_sha256,
                        ..
                    } => {
                        want_files = depth == 1 && decoded_sha256 == files_hash;
                        want_key = files && depth == 3 && decoded_sha256 == key_hash;
                        want_schema = depth == 1 && decoded_sha256 == schema_hash;
                        if want_key {
                            if entry_key_seen {
                                self.measurement.references_complete = false;
                            }
                            entry_key_seen = true;
                        }
                    }
                    TokenKind::String {
                        key: false,
                        decoded_len: 64,
                        ..
                    } if want_key => {
                        let mut raw_key = [0u8; 66];
                        if token.end.saturating_sub(token.start) != 66
                            || read_at(&source, token.start, &mut raw_key).ok() != Some(66)
                            || raw_key[0] != b'"'
                            || raw_key[65] != b'"'
                            || !self.key(&raw_key[1..65], true)
                        {
                            self.measurement.references_complete = false;
                        }
                        want_key = false;
                    }
                    TokenKind::Number if want_schema => {
                        let mut version = [0u8; 1];
                        schema_valid = token.end.saturating_sub(token.start) == 1
                            && read_at(&source, token.start, &mut version).ok() == Some(1)
                            && version[0] == b'5';
                        want_schema = false;
                    }
                    TokenKind::Null if want_key => want_key = false,
                    _ if want_key => {
                        self.measurement.references_complete = false;
                        want_key = false;
                    }
                    _ => {}
                }
            }
            reader.finish().map_err(|_| io::ErrorKind::InvalidData)?;
            self.measurement.references_complete &= schema_valid && saw_files;
            Ok(())
        }
    }
    pub(crate) fn observe(
        target: &MaintenanceTarget,
        memory: &CleanupMemory,
        cancel: &dyn Fn() -> bool,
    ) -> Result<Measurement, ResourceLimit> {
        let scratch_size = [&target.repository_root, &target.state_root]
            .iter()
            .map(|p| p.as_os_str().len())
            .sum::<usize>()
            .checked_add(
                target
                    .storage_root
                    .as_ref()
                    .map_or(0, |p| p.as_os_str().len()),
            )
            .and_then(|n| {
                n.checked_add(target.direct_pair.as_ref().map_or(0, |p| {
                    p.database.as_os_str().len() + p.manifest.as_os_str().len()
                }))
            })
            .and_then(|n| n.checked_mul(16))
            .and_then(|n| n.checked_add(65536))
            .ok_or(ResourceLimit::ArithmeticOverflow)?;
        let _scratch = memory.reserve(scratch_size)?;
        let direct = target.direct_pair.as_ref().map(|pair| {
            super::super::layout::direct::DirectLayout::new(&pair.database, &pair.manifest)
        });
        let artifacts = direct.as_ref().map(|layout| layout.artifact_root_path());
        let domain = match (&direct, &target.storage_root) {
            (Some(layout), _) => {
                super::super::maintenance_ownership::ReferenceDomain::direct(layout).ok()
            }
            (_, Some(storage)) => super::super::maintenance_ownership::ReferenceDomain::managed(
                &super::super::layout::managed::ManagedLayout::new(storage),
            )
            .ok(),
            _ => None,
        };
        let binding_before =
            super::super::maintenance_admission::observe_maintenance_binding(target, memory).ok();
        let epoch_before = domain.as_ref().and_then(|domain| {
            match super::super::maintenance_ownership::observe_reference_epoch(domain).ok()? {
                super::super::maintenance_ownership::EpochObservation::Verified(epoch) => {
                    Some(epoch)
                }
                _ => None,
            }
        });
        let storage_name = target
            .storage_root
            .as_ref()
            .filter(|path| path.parent() == Some(target.state_root.as_path()))
            .and_then(|path| path.file_name())
            .map(|name| name.as_encoded_bytes());
        let direct_artifacts = artifacts
            .as_ref()
            .filter(|path| path.parent() == Some(target.state_root.as_path()))
            .and_then(|path| path.file_name())
            .map(|name| name.as_encoded_bytes());
        let direct_db = target
            .direct_pair
            .as_ref()
            .filter(|pair| pair.database.parent() == Some(target.state_root.as_path()))
            .and_then(|pair| pair.database.file_name())
            .map(|name| name.as_encoded_bytes());
        let direct_manifest = target
            .direct_pair
            .as_ref()
            .filter(|pair| pair.manifest.parent() == Some(target.state_root.as_path()))
            .and_then(|pair| pair.manifest.file_name())
            .map(|name| name.as_encoded_bytes());
        let mut walker = Walker {
            memory,
            cancel,
            ids: memory.reserve(SLOTS * ID_SLOT)?.bytes(SLOTS * ID_SLOT)?,
            keys: memory.reserve(SLOTS * KEY_SLOT)?.bytes(SLOTS * KEY_SLOT)?,
            measurement: Measurement::default(),
            unknown_sizes: false,
            active: [0; 132],
            active_len: 0,
            storage_name,
            direct_artifacts,
            direct_db,
            direct_manifest,
        };
        walker.ids.as_mut_slice().fill(0);
        walker.keys.as_mut_slice().fill(0);
        let open = |path: &Path| {
            path_identity(path)
                .map_err(|_| io::Error::from(io::ErrorKind::InvalidData))
                .and_then(|identity| RootedDirectory::open_readonly_root(path, identity))
        };
        if let Some(storage) = &target.storage_root {
            if let Ok(root) = open(storage) {
                let active = (|| -> Result<_, io::Error> {
                    let mut file = root.open_readonly_file(b"active.json")?;
                    if file.metadata()?.len() > 1024 {
                        return Err(io::ErrorKind::InvalidData.into());
                    }
                    let mut bytes = [0u8; 1024];
                    let mut filled = 0;
                    loop {
                        let n = file.read(&mut bytes[filled..])?;
                        if n == 0 {
                            break;
                        }
                        filled += n;
                        if filled == bytes.len() {
                            break;
                        }
                    }
                    let active: super::super::managed::ActiveGeneration =
                        serde_json::from_slice(&bytes[..filled])
                            .map_err(|_| io::ErrorKind::InvalidData)?;
                    super::super::layout::generation::validate_generation_id(&active.generation_id)
                        .map_err(|_| io::ErrorKind::InvalidData)?;
                    walker.active[..4].copy_from_slice(b"gen-");
                    walker.active[4..4 + active.generation_id.len()]
                        .copy_from_slice(active.generation_id.as_bytes());
                    walker.active_len = 4 + active.generation_id.len();
                    let generations = root.open_directory_readonly(b"generations")?;
                    let generation =
                        generations.open_directory_readonly(&walker.active[..walker.active_len])?;
                    walker.scan_references(generation.open_readonly_file(b"manifest.json")?)?;
                    let generation_path = storage.join("generations").join(
                        std::str::from_utf8(&walker.active[..walker.active_len])
                            .map_err(|_| io::ErrorKind::InvalidData)?,
                    );
                    walker.walk(generation, Role::ActiveGraph, &generation_path)?;
                    Ok(())
                })();
                if active.is_err() {
                    walker.measurement.references_complete = false;
                    walker.measurement.complete = false;
                }
                // Give known retained physical objects category priority over
                // aliases encountered later in the general state namespace.
                match root.open_directory_readonly(b"artifacts") {
                    Ok(artifacts) => {
                        if walker
                            .walk(artifacts, Role::Artifacts, &storage.join("artifacts"))
                            .is_err()
                        {
                            walker.measurement.complete = false;
                            walker.unknown_sizes = true;
                        }
                    }
                    Err(_) => walker.measurement.complete = false,
                }
            }
        } else if let Some(pair) = &target.direct_pair {
            if let Some(parent) = pair.manifest.parent() {
                if let (Ok(root), Some(name)) = (open(parent), pair.manifest.file_name()) {
                    if root
                        .open_readonly_file(name.as_encoded_bytes())
                        .and_then(|file| walker.scan_references(file))
                        .is_err()
                    {
                        walker.measurement.references_complete = false;
                    }
                }
            }
        }
        if let Some(pair) = &target.direct_pair {
            let mut observe_file = |path: &Path| {
                if walker.file(path).is_err() {
                    walker.measurement.complete = false;
                    walker.unknown_sizes = true;
                }
            };
            observe_file(&pair.database);
            observe_file(&pair.manifest);
            for suffix in super::super::layout::sidecars::DIRECT_DB_SIDECAR_SUFFIXES {
                let mut sidecar = pair.database.as_os_str().to_os_string();
                sidecar.push(".");
                sidecar.push(suffix);
                observe_file(Path::new(&sidecar));
            }
            if let Some(artifacts) = &artifacts {
                if open(artifacts)
                    .and_then(|root| walker.walk(root, Role::Artifacts, artifacts))
                    .is_err()
                {
                    walker.measurement.complete = false;
                    walker.unknown_sizes = true;
                }
            }
        }
        if open(&target.state_root)
            .and_then(|root| walker.walk(root, Role::State, &target.state_root))
            .is_err()
        {
            walker.measurement.complete = false;
            walker.unknown_sizes = true;
        }
        if let Some(storage) = &target.storage_root {
            if open(storage)
                .and_then(|root| walker.walk(root, Role::Managed, storage))
                .is_err()
            {
                walker.measurement.complete = false;
                walker.unknown_sizes = true;
            }
        }
        let epoch_after = domain.as_ref().and_then(|domain| {
            match super::super::maintenance_ownership::observe_reference_epoch(domain).ok()? {
                super::super::maintenance_ownership::EpochObservation::Verified(epoch) => {
                    Some(epoch)
                }
                _ => None,
            }
        });
        walker.measurement.complete &= epoch_before.is_some() && epoch_before == epoch_after;
        let binding_after =
            super::super::maintenance_admission::observe_maintenance_binding(target, memory).ok();
        walker.measurement.complete &= binding_before.is_some() && binding_before == binding_after;
        walker.measurement.complete &= walker.measurement.references_complete && !cancel();
        if walker.unknown_sizes {
            walker.measurement.total.logical = None;
            walker.measurement.total.allocated = None;
            walker.measurement.unknown.logical = None;
            walker.measurement.unknown.allocated = None;
            walker.measurement.categories[UNKNOWN].logical = None;
            walker.measurement.categories[UNKNOWN].allocated = None;
        }
        Ok(walker.measurement)
    }
}

#[cfg(test)]
mod tests;
