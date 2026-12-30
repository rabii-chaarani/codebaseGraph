use crate::api::context::{
    resolve_identity_path, resolve_repository_root, RepoRuntime, RepositoryIdentity,
};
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
    // The parent owns worker.lock, which maintenance needs to reacquire.
    #[serde(skip)]
    pub(crate) supervised: bool,
}

#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
pub(crate) enum MaterializationIntent {
    #[default]
    ExplicitBuild,
    Refresh,
}

mod defaults;

mod binding;
mod identity;
pub(super) use identity::*;
mod roots;
mod selector;
pub(super) use roots::*;
fn resolve_materialization_path(path: &Path) -> Result<PathBuf, String> {
    resolve_identity_path(path, None)
}

mod transport;
pub(super) fn resolved_source_root(options: &MaterializeOptions) -> Result<PathBuf, String> {
    resolve_repository_root(options.source_root.as_deref())
}

#[cfg(test)]
mod tests;
