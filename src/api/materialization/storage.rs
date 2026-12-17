use super::manifest::read_manifest;
use super::options::{MaterializationIntent, MaterializeOptions};
use super::report::{append_cleanup_error, append_cleanup_errors};
use crate::api::contracts::RepoSelector;
use crate::protocol::NativeManifest;
use crate::storage::direct::{DirectStore, DirectWriteSession};
use crate::storage::layout::{
    direct::DirectLayout, sidecars::DIRECT_DB_SIDECAR_SUFFIXES, RepositoryLayout,
};
use crate::storage::managed::{GraphStorage, ManagedStore, ManagedWriteSession, StorageMode};
use crate::storage::run_workspace::{RunPhase, RunWorkspace};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug)]
pub(super) enum StorageExecution {
    Direct {
        db_path: PathBuf,
        manifest_path: PathBuf,
        artifact_root: PathBuf,
        session: DirectWriteSession,
        workspace: RunWorkspace,
        previous_manifest: Option<NativeManifest>,
    },
    Managed {
        artifact_root: PathBuf,
        session: ManagedWriteSession,
        previous_manifest: Option<NativeManifest>,
        store: ManagedStore,
    },
}

impl StorageExecution {
    pub(super) fn phase_owner_scope(
        &self,
    ) -> Option<crate::storage::run_workspace::ParentRunScope> {
        match self {
            Self::Direct { workspace, .. } => workspace.phase_owner_scope(),
            Self::Managed { session, .. } => session.phase_owner_scope(),
        }
    }

    pub(super) fn phase_workspace_root(&self) -> PathBuf {
        match self {
            Self::Direct { session, .. } => session.phase_workspace_root(),
            Self::Managed { session, .. } => session.phase_workspace_root(),
        }
    }

    pub(super) fn storage_format(&self) -> &'static str {
        match self {
            Self::Direct { .. } => "direct",
            Self::Managed { .. } => "managed_v2",
        }
    }

    pub(super) fn active_generation(&self) -> Option<String> {
        match self {
            Self::Direct { .. } => None,
            Self::Managed { session, .. } => session
                .base_generation
                .as_ref()
                .map(|generation| generation.generation_id.clone()),
        }
    }

    pub(super) fn request_db_path(&self) -> PathBuf {
        match self {
            Self::Direct { session, .. } => session.db_candidate_path(),
            Self::Managed { session, .. } => session.candidate_db_path(),
        }
    }

    pub(super) fn request_manifest_path(&self) -> PathBuf {
        match self {
            Self::Direct { session, .. } => session.manifest_candidate_path(),
            Self::Managed { session, .. } => session.candidate_manifest_path(),
        }
    }

    pub(super) fn staging_root(&self) -> PathBuf {
        match self {
            Self::Direct { workspace, .. } => workspace.staging_root(),
            Self::Managed { session, .. } => session.staging_root().unwrap_or_else(|| {
                run_root_from_candidate(session.candidate.paths().root()).join("staging")
            }),
        }
    }

    pub(super) fn previous_manifest(&self) -> &Option<NativeManifest> {
        match self {
            Self::Direct {
                previous_manifest, ..
            }
            | Self::Managed {
                previous_manifest, ..
            } => previous_manifest,
        }
    }

    pub(super) fn artifact_root(&self) -> &Path {
        match self {
            Self::Direct { artifact_root, .. } | Self::Managed { artifact_root, .. } => {
                artifact_root
            }
        }
    }
}
pub(super) fn prepare_storage_execution(
    options: &MaterializeOptions,
) -> Result<StorageExecution, String> {
    let selector = RepoSelector {
        repo_root: options.source_root.clone(),
        config_path: options.config.clone(),
        db_path: options.db.clone(),
        manifest_path: options.manifest.clone(),
    };
    let explicit_rebuild = options.intent == MaterializationIntent::ExplicitBuild
        && options.mode == "full"
        && !options.plan_only;
    let mut runtime = if explicit_rebuild {
        crate::api::context::resolve_runtime_for_rebuild(&selector)
    } else {
        crate::api::context::resolve_runtime(&selector)
    }
    .map_err(|error| format!("failed to resolve materialization storage target: {error}"))?;
    runtime.active_read = None;
    runtime.direct_read = None;
    let managed_storage_root = options.storage_root.clone().or_else(|| {
        matches!(runtime.storage_mode, StorageMode::ManagedV2)
            .then(|| runtime.storage_root.clone())
            .flatten()
    });
    match managed_storage_root {
        Some(storage_root) => {
            let store = GraphStorage::managed(storage_root.clone());
            let session = store
                .begin_write()
                .map_err(|error| format!("failed to create managed write session: {error}"))?;
            let previous_manifest = match session
                .base_manifest_path()
                .map_err(|error| error.to_string())?
            {
                Some(path) if path.exists() => Some(read_manifest(&path)?),
                _ => None,
            };
            Ok(StorageExecution::Managed {
                artifact_root: store.layout().artifacts_root(),
                session,
                previous_manifest,
                store,
            })
        }
        None => {
            let layout = DirectLayout::new(runtime.db_path.clone(), runtime.manifest_path.clone());
            let artifact_root = layout.artifact_root_path();
            let store = DirectStore::new(layout.clone())
                .map_err(|error| format!("failed to prepare direct storage target: {error}"))?;
            let session = if explicit_rebuild {
                store.begin_write_explicit_rebuild()
            } else {
                store.begin_write()
            }
            .map_err(|error| format!("failed to create direct write session: {error}"))?;
            let previous_manifest = if runtime.manifest_path.exists() {
                Some(read_manifest(&runtime.manifest_path)?)
            } else {
                None
            };
            let reference_domain =
                crate::storage::maintenance::lifecycle::ownership::ReferenceDomain::direct(&layout)
                    .map_err(|error| error.to_string())?;
            let mut workspace = RunWorkspace::create_scoped(
                RepositoryLayout::new(&runtime.state_dir)
                    .state_root()
                    .join("direct-runs"),
                &reference_domain,
                None,
            )
            .map_err(|error| format!("failed to create direct run workspace: {error}"))?;
            workspace
                .set_cleanup_barrier(session.phase_workspace_root())
                .map_err(|error| format!("failed to protect direct run workspace: {error}"))?;
            workspace
                .mark_phase(RunPhase::Staged, None, None)
                .map_err(|error| format!("failed to stage direct run workspace: {error}"))?;
            Ok(StorageExecution::Direct {
                db_path: runtime.db_path,
                manifest_path: runtime.manifest_path,
                artifact_root,
                session,
                workspace,
                previous_manifest,
            })
        }
    }
}

pub(super) fn run_root_from_candidate(candidate_root: &Path) -> PathBuf {
    candidate_root
        .parent()
        .and_then(Path::parent)
        .map(Path::to_path_buf)
        .unwrap_or_else(|| candidate_root.to_path_buf())
}

mod candidate;
use candidate::cleanup_direct_candidate;
mod cancel;
mod discard;
mod remove;

#[cfg(test)]
mod tests;
