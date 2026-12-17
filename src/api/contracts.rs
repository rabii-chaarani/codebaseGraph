mod lifecycle;
use serde::{Deserialize, Serialize};
use std::{path::PathBuf, time::Duration};

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct RepoSelector {
    pub repo_root: Option<PathBuf>,
    pub config_path: Option<PathBuf>,
    pub db_path: Option<PathBuf>,
    pub manifest_path: Option<PathBuf>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NodeRef {
    pub id: String,
    pub kind: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "operation", content = "request")]
pub enum OperationRequest {
    Health(HealthRequest),
    Search(SearchRequest),
    Context(ContextRequest),
    Query(QueryRequest),
    Materialize(MaterializationRequest),
    Plan(MaterializationRequest),
    Catalog {
        kind: String,
        group: Option<String>,
        output_format: OutputFormat,
    },
    Setup(RepositoryLifecycleRequest),
    Reinstall(RepositoryLifecycleRequest),
    Uninstall(RepositoryLifecycleRequest),
    InstallMcp(McpInstallRequest),
    Refresh(RefreshRequest),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OperationInvocation {
    pub repo: RepoSelector,
    pub arguments: serde_json::Value,
    pub output_format: OutputFormat,
}

mod operation;
mod output;
mod selector;
mod transport;
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum OutputFormat {
    #[default]
    Typed,
    Block,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HealthRequest {
    pub repo: RepoSelector,
    #[serde(default)]
    pub confirm_legacy_quiescence: bool,
    pub refresh_status: Option<serde_json::Value>,
    pub output_format: OutputFormat,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchRequest {
    pub repo: RepoSelector,
    pub query: String,
    #[serde(default = "default_graph_layer")]
    pub layer: String,
    pub profile: String,
    pub limit: usize,
    pub budget: usize,
    pub context_limit: usize,
    pub max_depth: Option<usize>,
    pub detail: String,
    pub output_format: OutputFormat,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContextRequest {
    pub repo: RepoSelector,
    pub query: Option<String>,
    #[serde(default = "default_graph_layer")]
    pub layer: String,
    pub profile: String,
    pub limit: usize,
    pub budget: usize,
    pub context_limit: usize,
    pub max_depth: Option<usize>,
    pub detail: String,
    pub node_id: Option<String>,
    pub node_type: Option<String>,
    pub output_format: OutputFormat,
}

fn default_graph_layer() -> String {
    "semantic".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QueryRequest {
    pub repo: RepoSelector,
    pub statement: String,
    pub parameters: serde_json::Value,
    pub limit: usize,
    pub output_format: OutputFormat,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MaterializationRequest {
    pub repo: RepoSelector,
    pub native_request_path: Option<PathBuf>,
    pub source_root: Option<String>,
    pub mode: String,
    pub include_fts: bool,
    pub use_git: bool,
    pub git_diff: bool,
    pub git_base: Option<String>,
    pub include_patterns: Vec<String>,
    pub exclude_patterns: Vec<String>,
    pub candidate_paths: Vec<String>,
    pub parallel: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub spill_chunk_mib: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_parallelism: Option<usize>,
    pub progress: bool,
    pub output_format: OutputFormat,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RepositoryLifecycleRequest {
    pub repo: RepoSelector,
    pub action: String,
    pub output_format: OutputFormat,
    pub dry_run: bool,
    pub mcp_client: Option<String>,
    /// Agent-loop hook policy. `auto` follows `mcp_client`; `none` leaves
    /// existing hook files untouched.
    #[serde(default = "default_agent_hooks_selection")]
    pub agent_hooks: String,
    pub mcp_config_path: Option<PathBuf>,
    pub instructions_target: Option<String>,
    pub skip_mcp_config: bool,
    #[serde(default)]
    pub mcp_transport: McpTransport,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mcp_daemon_port: Option<u16>,
    pub mode: String,
    pub include_fts: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct McpInstallRequest {
    pub repo: RepoSelector,
    pub client: String,
    pub scope: String,
    pub name: Option<String>,
    pub client_config_path: Option<PathBuf>,
    /// Agent-loop hook policy for this MCP install operation.
    #[serde(default = "default_agent_hooks_selection")]
    pub agent_hooks: String,
    pub dry_run: bool,
    #[serde(default)]
    pub transport: McpTransport,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub daemon_port: Option<u16>,
    pub output_format: OutputFormat,
}

fn default_agent_hooks_selection() -> String {
    "auto".to_string()
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum McpTransport {
    #[default]
    Auto,
    Stdio,
    HttpDaemon,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RefreshRequest {
    pub repo: RepoSelector,
    pub paths: Vec<String>,
    pub mode: String,
    pub include_fts: bool,
    pub parallel: bool,
    pub progress: bool,
    pub output_format: OutputFormat,
}

#[derive(Clone, Copy, Debug)]
pub struct RefreshLoopConfig {
    pub poll_interval: Duration,
    pub debounce: Duration,
    pub max_wait: Duration,
    pub max_iterations: Option<usize>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RefreshBackend {
    Auto,
    Native,
    Poll,
}

#[derive(Clone, Copy, Debug)]
pub struct RefreshWatchConfig {
    pub backend: RefreshBackend,
    pub loop_config: RefreshLoopConfig,
    pub once: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RefreshWatchSummary {
    pub rebuilt: usize,
    pub deleted: usize,
    pub skipped: bool,
    pub database_written: bool,
}

pub trait RefreshWatchObserver {
    fn on_success(
        &mut self,
        backend: Option<&str>,
        summary: &RefreshWatchSummary,
        event_count: usize,
        changed_paths: usize,
    ) -> Result<(), String>;

    fn on_error(
        &mut self,
        backend: &str,
        error: &str,
        retrying: bool,
        event_count: usize,
        changed_paths: usize,
    ) -> Result<(), String>;

    fn on_fallback(&mut self, backend: &str, reason: &str) -> Result<(), String>;
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OperationResponse {
    pub operation: String,
    pub output_format: OutputFormat,
    pub payload: serde_json::Value,
    pub diagnostics: Vec<String>,
}

impl OperationResponse {
    pub fn from_payload(
        operation: &str,
        output_format: OutputFormat,
        payload: serde_json::Value,
    ) -> Self {
        Self {
            operation: operation.to_string(),
            output_format,
            payload,
            diagnostics: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApiError {
    pub code: String,
    pub message: String,
    pub details: Option<serde_json::Value>,
    pub retryable: bool,
}

mod error;
#[cfg(test)]
mod tests;
