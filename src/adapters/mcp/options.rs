use crate::adapters::required_arg;
use crate::api::context::{GraphRefreshBackend, GraphRefreshPolicy};
use crate::api::{CoordinatorCodebaseGraphApi, RepoSelector};
use std::path::PathBuf;
mod common;
mod refresh;
mod settings;
mod values;
#[derive(Clone, Debug, Default)]
pub(crate) struct McpServeOptions {
    pub(in crate::adapters) repo_root: Option<PathBuf>,
    pub(in crate::adapters) config: Option<PathBuf>,
    pub(in crate::adapters) db: Option<PathBuf>,
    pub(in crate::adapters) manifest: Option<PathBuf>,
    pub(in crate::adapters) api: Option<CoordinatorCodebaseGraphApi>,
    pub(in crate::adapters) refresh_policy: Option<GraphRefreshPolicy>,
    pub(in crate::adapters) refresh_backend: Option<GraphRefreshBackend>,
    pub(in crate::adapters) spill_chunk_mib: Option<u64>,
    pub(in crate::adapters) max_parallelism: Option<usize>,
}

mod limits;
mod runtime;
mod serve;
