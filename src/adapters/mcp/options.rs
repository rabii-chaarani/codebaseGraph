use crate::adapters::required_arg;
use crate::api::context::{GraphRefreshBackend, GraphRefreshPolicy};
use crate::api::{CoordinatorCodebaseGraphApi, RepoSelector};
use std::path::PathBuf;
mod bind;
mod common;
mod http;
mod http_args;
mod http_values;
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

mod auth;
mod runtime;
mod serve;
#[derive(Clone, Debug)]
pub(crate) struct McpHttpOptions {
    pub(in crate::adapters) serve: McpServeOptions,
    pub(in crate::adapters) host: String,
    pub(in crate::adapters) port: u16,
    pub(in crate::adapters) endpoint_path: String,
    pub(in crate::adapters) allow_remote: bool,
    pub(in crate::adapters) auth_token: Option<String>,
}

mod limits;
#[cfg(test)]
mod tests;
