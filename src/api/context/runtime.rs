use super::config::{read_install_config, GraphInstallConfig, INSTALL_CONFIG_SCHEMA_VERSION};
use super::selector::{bind_repo_selector, resolve_config_path, RepoPaths};
use crate::api::contracts::RepoSelector;
use crate::storage::direct::DirectStore;
use crate::storage::layout::{direct::DirectLayout, managed::ManagedLayout, RepositoryLayout};
use crate::storage::locks::WriterLease;
use crate::storage::managed::{GraphStorage, ManagedReadSnapshot, StorageMode};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

#[derive(Debug, Clone)]
pub(crate) struct RepoRuntime {
    pub repo_root: PathBuf,
    pub state_dir: PathBuf,
    pub db_path: PathBuf,
    pub manifest_path: PathBuf,
    pub config_path: Option<PathBuf>,
    pub storage_mode: StorageMode,
    pub storage_root: Option<PathBuf>,
    pub active_generation: Option<String>,
    pub writable: bool,
    pub cleanup_pending: bool,
    pub pending_runs: usize,
    #[allow(dead_code)]
    pub active_read: Option<Arc<ManagedReadSnapshot>>,
    #[allow(dead_code)]
    pub direct_read: Option<Arc<WriterLease>>,
}

impl RepoRuntime {
    pub(crate) fn storage_format(&self) -> &'static str {
        match self.storage_mode {
            StorageMode::Direct => "direct",
            StorageMode::LegacyManagedV1 => "legacy_v1",
            StorageMode::ManagedV2 => "managed_v2",
        }
    }

    pub(crate) fn require_graph_write(&self) -> Result<(), String> {
        if self.legacy_schema_version().is_some() {
            return Err(format!(
                "legacy installed graph storage requires reinstall before writes; run `{}`",
                self.reinstall_command()
            ));
        }
        Ok(())
    }

    pub(crate) fn release_read_leases(&mut self) {
        self.active_read = None;
        self.direct_read = None;
    }

    pub(crate) fn legacy_schema_version(&self) -> Option<u64> {
        matches!(self.storage_mode, StorageMode::LegacyManagedV1).then_some(1)
    }

    pub(crate) fn remediation(&self) -> Option<String> {
        self.legacy_schema_version()
            .map(|_| format!("Run `{}`.", self.reinstall_command()))
    }

    fn reinstall_command(&self) -> String {
        format!(
            "codebase-graph reinstall --repo-root {}",
            self.repo_root.display()
        )
    }
}

pub(crate) fn resolve_runtime(selector: &RepoSelector) -> Result<RepoRuntime, String> {
    resolve_runtime_with_rebuild(selector, false)
}

/// An explicit full build may establish a new Direct incarnation without
/// treating retired bytes as a committed readable graph. begin_write still
/// performs actual ownership acquisition and required publication recovery.
pub(crate) fn resolve_runtime_for_rebuild(selector: &RepoSelector) -> Result<RepoRuntime, String> {
    resolve_runtime_with_rebuild(selector, true)
}

fn resolve_runtime_with_rebuild(
    selector: &RepoSelector,
    explicit_rebuild: bool,
) -> Result<RepoRuntime, String> {
    let selector = bind_repo_selector(selector)?;
    let repo_root = selector
        .repo_root
        .clone()
        .ok_or_else(|| "repository selector did not resolve a repository root".to_string())?;
    let paths = RepoPaths::derive(&repo_root);
    let config_path = selector
        .config_path
        .clone()
        .unwrap_or_else(|| paths.config_path.clone());
    let config = if config_path.exists() {
        Some(read_install_config(&config_path)?)
    } else {
        None
    };

    let schema_version = if selector.db_path.is_some() || selector.manifest_path.is_some() {
        None
    } else {
        config.as_ref().and_then(|value| value.schema_version)
    };
    match schema_version {
        Some(2) | Some(INSTALL_CONFIG_SCHEMA_VERSION) => {
            resolve_managed_runtime(repo_root, paths, config_path, config.as_ref())
        }
        Some(1) => Ok(RepoRuntime {
            repo_root: repo_root.clone(),
            state_dir: paths.state_dir.clone(),
            db_path: config
                .as_ref()
                .and_then(|value| value.database_path.as_deref())
                .map(|path| resolve_config_path(path, &config_path))
                .unwrap_or(paths.db_path),
            manifest_path: config
                .as_ref()
                .and_then(|value| value.manifest_path.as_deref())
                .map(|path| resolve_config_path(path, &config_path))
                .unwrap_or(paths.manifest_path),
            config_path: Some(config_path),
            storage_mode: StorageMode::LegacyManagedV1,
            storage_root: None,
            active_generation: None,
            writable: false,
            cleanup_pending: false,
            pending_runs: 0,
            active_read: None,
            direct_read: None,
        }),
        Some(other) => Err(format!(
            "unsupported graph storage schema_version {other} in {}",
            config_path.display()
        )),
        None => resolve_direct_runtime(
            repo_root,
            paths,
            config_path,
            config.as_ref(),
            &selector,
            explicit_rebuild,
        ),
    }
}

fn resolve_direct_runtime(
    repo_root: PathBuf,
    paths: RepoPaths,
    config_path: PathBuf,
    config: Option<&GraphInstallConfig>,
    selector: &RepoSelector,
    explicit_rebuild: bool,
) -> Result<RepoRuntime, String> {
    let db_path = selector
        .db_path
        .clone()
        .or_else(|| {
            config
                .and_then(|value| value.database_path.as_deref())
                .map(|path| resolve_config_path(path, &config_path))
        })
        .unwrap_or(paths.db_path);
    let manifest_path = selector
        .manifest_path
        .clone()
        .or_else(|| {
            config
                .and_then(|value| value.manifest_path.as_deref())
                .map(|path| resolve_config_path(path, &config_path))
        })
        .unwrap_or(paths.manifest_path);
    let direct_read = if explicit_rebuild {
        None
    } else {
        resolve_direct_read(&db_path, &manifest_path)?
    };
    let (run_cleanup_pending, pending_runs) = direct_run_presence(&paths.state_dir);
    let candidate_cleanup_pending = DirectStore::new(DirectLayout::new(&db_path, &manifest_path))
        .map(|store| store.candidate_cleanup_pending())
        .unwrap_or(true);
    Ok(RepoRuntime {
        repo_root,
        state_dir: paths.state_dir,
        db_path,
        manifest_path,
        config_path: config_path.exists().then_some(config_path),
        storage_mode: StorageMode::Direct,
        storage_root: None,
        active_generation: None,
        writable: true,
        cleanup_pending: run_cleanup_pending || candidate_cleanup_pending,
        pending_runs,
        active_read: None,
        direct_read,
    })
}

/// Bounded, noncreating presence diagnostic. Collection and complete accounting
/// belong to the maintenance worker; runtime resolution never sweeps runs.
pub(super) fn direct_run_presence(state_dir: &Path) -> (bool, usize) {
    use crate::storage::locks::{path_identity, RootedDirectory};
    let path = state_dir.join("direct-runs");
    match fs::symlink_metadata(&path) {
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return (false, 0),
        Ok(metadata) if metadata.is_dir() && !metadata.file_type().is_symlink() => {}
        _ => return (true, 0),
    }
    let root = match path_identity(&path)
        .ok()
        .and_then(|identity| RootedDirectory::open_readonly_root(&path, identity).ok())
    {
        Some(root) => root,
        None => return (true, 0),
    };
    let mut first = false;
    let mut known_run = 0;
    let result = root.visit_entries(&mut [0; 4096], &mut |name| {
        first = true;
        known_run = usize::from(root.open_directory_readonly(name).is_ok());
        Err(std::io::ErrorKind::Interrupted.into())
    });
    (first || result.is_err(), known_run)
}

// Required recovery may have no run journal to replay while optional cleanup
// controls remain unusable. Keep that legacy pending diagnostic conservative
// through fixed, noncreating observations; do not scan or repair graph state.
fn managed_cleanup_controls_pending(layout: &ManagedLayout) -> bool {
    use {
        crate::storage::maintenance::lifecycle::ownership::observe_reference_epoch,
        crate::storage::maintenance::lifecycle::ownership::EpochObservation,
        crate::storage::maintenance::lifecycle::ownership::ReferenceDomain,
    };
    let Ok(domain) = ReferenceDomain::managed(layout) else {
        return true;
    };
    let Ok(EpochObservation::Verified(epoch)) = observe_reference_epoch(&domain) else {
        return true;
    };
    if epoch.counter() == u64::MAX {
        return true;
    }
    match fs::symlink_metadata(domain.artifact_root().join(".reference-epoch")) {
        Ok(metadata) => !metadata.is_file() || metadata.permissions().readonly(),
        Err(_) => true,
    }
}

fn resolve_managed_runtime(
    repo_root: PathBuf,
    paths: RepoPaths,
    config_path: PathBuf,
    config: Option<&GraphInstallConfig>,
) -> Result<RepoRuntime, String> {
    let storage_root = config
        .and_then(|value| value.storage_root.as_deref())
        .map(|path| resolve_config_path(path, &config_path))
        .unwrap_or_else(|| {
            RepositoryLayout::new(&paths.state_dir)
                .managed()
                .storage_root()
                .to_path_buf()
        });
    let store = GraphStorage::managed(storage_root.clone());
    let recovery = store
        .recover_for_read()
        .map_err(|error| error.to_string())?;
    let cleanup_pending = recovery.janitor.pending || !recovery.recovery.observation_complete;
    let cleanup = recovery.janitor.legacy;
    let snapshot = store
        .resolve_active_read()
        .map_err(|error| error.to_string())?;
    let (db_path, manifest_path, active_generation, active_read) = match snapshot {
        Some(snapshot) => {
            let snapshot = Arc::new(snapshot);
            (
                snapshot.db_path.clone(),
                snapshot.manifest_path.clone(),
                Some(snapshot.generation_id.clone()),
                Some(snapshot),
            )
        }
        None => (
            paths.db_path.clone(),
            paths.manifest_path.clone(),
            None,
            None,
        ),
    };
    let cleanup_pending = cleanup_pending
        || (active_read.is_some()
            && managed_cleanup_controls_pending(&ManagedLayout::new(&storage_root)));
    Ok(RepoRuntime {
        repo_root,
        state_dir: paths.state_dir,
        db_path,
        manifest_path,
        config_path: Some(config_path),
        storage_mode: StorageMode::ManagedV2,
        storage_root: Some(storage_root),
        active_generation,
        writable: true,
        cleanup_pending: cleanup_pending
            || cleanup.retired_generations_pending > 0
            || cleanup.run_recovery.skipped_locked > 0,
        pending_runs: cleanup.run_recovery.skipped_locked,
        active_read,
        direct_read: None,
    })
}

fn resolve_direct_read(
    db_path: &Path,
    manifest_path: &Path,
) -> Result<Option<Arc<WriterLease>>, String> {
    let layout = DirectLayout::new(db_path, manifest_path);
    let store = DirectStore::new(layout.clone()).map_err(|error| error.to_string())?;
    store
        .ensure_not_retired()
        .map_err(|error| error.to_string())?;
    if !db_path.exists()
        && !manifest_path.exists()
        && !layout.journal_path().exists()
        && !layout.db_candidate_path().exists()
        && !layout.manifest_candidate_path().exists()
    {
        return Ok(None);
    }
    store
        .begin_read()
        .map(Arc::new)
        .map(Some)
        .map_err(|error| format!("failed to recover direct graph publication: {error}"))
}
