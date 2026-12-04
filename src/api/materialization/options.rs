use crate::api::context::{
    resolve_identity_path, resolve_repository_root, RepoRuntime, RepositoryIdentity,
};
#[cfg(test)]
use crate::api::contracts::OutputFormat;
use crate::api::contracts::{MaterializationRequest, RepoSelector};
use crate::storage::managed::StorageMode;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Clone, Debug, Deserialize, Serialize)]
pub(crate) struct MaterializeOptions {
    pub(crate) native_request: Option<PathBuf>,
    #[serde(default)]
    pub(crate) native_request_unbound: bool,
    pub(crate) source_root: Option<PathBuf>,
    pub(crate) config: Option<PathBuf>,
    pub(crate) db: Option<PathBuf>,
    pub(crate) manifest: Option<PathBuf>,
    pub(crate) storage_root: Option<PathBuf>,
    pub(crate) mode: String,
    pub(crate) include_fts: bool,
    pub(crate) use_git: bool,
    pub(crate) git_diff: bool,
    pub(crate) git_base: Option<String>,
    pub(crate) include_patterns: Vec<String>,
    pub(crate) exclude_patterns: Vec<String>,
    pub(crate) candidate_paths: Vec<String>,
    pub(crate) parallel: bool,
    pub(crate) spill_chunk_mib: Option<u64>,
    pub(crate) max_parallelism: Option<usize>,
    pub(crate) progress: bool,
    pub(crate) plan_only: bool,
    pub(crate) intent: MaterializationIntent,
}

#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
pub(crate) enum MaterializationIntent {
    #[default]
    ExplicitBuild,
    Refresh,
}

impl Default for MaterializeOptions {
    fn default() -> Self {
        Self {
            native_request: None,
            native_request_unbound: false,
            source_root: None,
            config: None,
            db: None,
            manifest: None,
            storage_root: None,
            mode: String::new(),
            include_fts: false,
            use_git: false,
            git_diff: false,
            git_base: None,
            include_patterns: Vec::new(),
            exclude_patterns: Vec::new(),
            candidate_paths: Vec::new(),
            parallel: true,
            spill_chunk_mib: None,
            max_parallelism: None,
            progress: false,
            plan_only: false,
            intent: MaterializationIntent::ExplicitBuild,
        }
    }
}

impl MaterializeOptions {
    pub(crate) fn from_request(
        request: &MaterializationRequest,
        runtime: &RepoRuntime,
        plan_only: bool,
    ) -> Self {
        Self {
            native_request: request.native_request_path.clone(),
            native_request_unbound: request.native_request_path.is_some()
                && matches!(&runtime.storage_mode, &StorageMode::Direct)
                && request.repo.repo_root.is_none()
                && request.repo.config_path.is_none()
                && request.source_root.is_none(),
            source_root: Some(runtime.repo_root.clone()),
            config: runtime.config_path.clone(),
            db: Some(runtime.db_path.clone()),
            manifest: Some(runtime.manifest_path.clone()),
            storage_root: runtime.storage_root.clone(),
            mode: request.mode.clone(),
            include_fts: request.include_fts,
            use_git: request.use_git,
            git_diff: request.git_diff,
            git_base: request.git_base.clone(),
            include_patterns: request.include_patterns.clone(),
            exclude_patterns: request.exclude_patterns.clone(),
            candidate_paths: request.candidate_paths.clone(),
            parallel: request.parallel,
            spill_chunk_mib: request.spill_chunk_mib,
            max_parallelism: request.max_parallelism,
            progress: request.progress,
            plan_only,
            ..Self::default()
        }
    }
}

pub(super) fn capture_materialization_identity(
    options: &MaterializeOptions,
) -> Result<Option<RepositoryIdentity>, String> {
    // A standalone native request has always been allowed to choose its own
    // source root while the caller supplies only direct output paths. There is
    // no caller-bound repository tuple to validate in that mode.
    if options.native_request_unbound && options.storage_root.is_none() {
        return Ok(None);
    }
    RepositoryIdentity::capture(&RepoSelector {
        repo_root: options.source_root.clone(),
        config_path: options.config.clone(),
        db_path: options.db.clone(),
        manifest_path: options.manifest.clone(),
    })
    .map(Some)
    .map_err(|error| format!("failed to capture materialization repository identity: {error}"))
}

pub(super) fn validate_native_request_identity(
    identity: Option<&RepositoryIdentity>,
    request_source_root: &str,
) -> Result<(), String> {
    let Some(identity) = identity else {
        return Ok(());
    };
    let request_root = resolve_materialization_path(Path::new(request_source_root))?;
    if request_root == identity.repo_root {
        return Ok(());
    }
    Err(format!(
        "materialization source root {} does not match selected repository root {}",
        request_root.display(),
        identity.repo_root.display()
    ))
}

pub(super) fn validate_configured_storage_root(
    options: &MaterializeOptions,
    identity: Option<&RepositoryIdentity>,
) -> Result<(), String> {
    let Some(identity) = identity else {
        return Ok(());
    };
    let Some(configured_storage_root) = identity.storage_root.as_deref() else {
        return Ok(());
    };
    let Some(selected_storage_root) = options.storage_root.as_deref() else {
        return Ok(());
    };
    let selected_storage_root = resolve_materialization_path(selected_storage_root)?;
    if selected_storage_root == configured_storage_root {
        return Ok(());
    }
    Err(format!(
        "materialization storage root {} does not match configured repository storage root {}",
        selected_storage_root.display(),
        configured_storage_root.display()
    ))
}

fn resolve_materialization_path(path: &Path) -> Result<PathBuf, String> {
    resolve_identity_path(path, None)
}

#[cfg(test)]
pub(crate) fn materialization_request(
    options: &MaterializeOptions,
    output_format: OutputFormat,
) -> Result<MaterializationRequest, String> {
    Ok(MaterializationRequest {
        repo: RepoSelector {
            repo_root: options.source_root.clone(),
            config_path: options.config.clone(),
            db_path: options.db.clone(),
            manifest_path: options.manifest.clone(),
        },
        native_request_path: options.native_request.clone(),
        source_root: options
            .source_root
            .as_ref()
            .map(|path| path.to_string_lossy().to_string()),
        mode: options.mode.clone(),
        include_fts: options.include_fts,
        use_git: options.use_git,
        git_diff: options.git_diff,
        git_base: options.git_base.clone(),
        include_patterns: options.include_patterns.clone(),
        exclude_patterns: options.exclude_patterns.clone(),
        candidate_paths: options.candidate_paths.clone(),
        parallel: options.parallel,
        spill_chunk_mib: options.spill_chunk_mib,
        max_parallelism: options.max_parallelism,
        progress: options.progress,
        output_format,
    })
}

pub(super) fn resolved_source_root(options: &MaterializeOptions) -> Result<PathBuf, String> {
    resolve_repository_root(options.source_root.as_deref())
}
