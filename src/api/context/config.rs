use super::selector::{bind_repo_selector, RepoPaths};
use crate::api::contracts::RepoSelector;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

pub(crate) const INSTALL_CONFIG_SCHEMA_VERSION: u64 = 3;
pub(crate) const DEFAULT_SPILL_CHUNK_MIB: u64 = 32;
pub(crate) const DEFAULT_MAX_PARALLELISM: usize = 2;
pub(crate) const DEFAULT_RECONCILE_INTERVAL_MS: u64 = 30_000;

const fn default_true() -> bool {
    true
}

const fn default_spill_chunk_mib() -> u64 {
    DEFAULT_SPILL_CHUNK_MIB
}

const fn default_max_parallelism() -> usize {
    DEFAULT_MAX_PARALLELISM
}

const fn default_reconcile_interval_ms() -> u64 {
    DEFAULT_RECONCILE_INTERVAL_MS
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct GraphInstallMaterializationConfig {
    #[serde(default)]
    pub include: Vec<String>,
    #[serde(default)]
    pub exclude: Vec<String>,
    #[serde(default = "default_true")]
    pub include_fts: bool,
    #[serde(default = "default_spill_chunk_mib")]
    pub spill_chunk_mib: u64,
    #[serde(default = "default_max_parallelism")]
    pub max_parallelism: usize,
}

impl Default for GraphInstallMaterializationConfig {
    fn default() -> Self {
        Self {
            include: Vec::new(),
            exclude: Vec::new(),
            include_fts: true,
            spill_chunk_mib: DEFAULT_SPILL_CHUNK_MIB,
            max_parallelism: DEFAULT_MAX_PARALLELISM,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub(crate) enum GraphRefreshPolicy {
    Off,
    #[default]
    Leader,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub(crate) enum GraphRefreshBackend {
    #[default]
    Auto,
    Poll,
    Native,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct GraphInstallRefreshConfig {
    #[serde(default)]
    pub policy: GraphRefreshPolicy,
    #[serde(default)]
    pub backend: GraphRefreshBackend,
    #[serde(default = "default_reconcile_interval_ms")]
    pub reconcile_interval_ms: u64,
}

impl Default for GraphInstallRefreshConfig {
    fn default() -> Self {
        Self {
            policy: GraphRefreshPolicy::default(),
            backend: GraphRefreshBackend::default(),
            reconcile_interval_ms: DEFAULT_RECONCILE_INTERVAL_MS,
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub(crate) struct GraphInstallMcpConfig {
    #[serde(default)]
    pub server_name: String,
    #[serde(default)]
    pub command: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub http: Option<GraphInstallMcpHttpConfig>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub(crate) struct GraphInstallMcpHttpConfig {
    #[serde(default)]
    pub url: String,
    #[serde(default)]
    pub service_id: String,
    #[serde(default)]
    pub transport_version: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub(crate) struct GraphInstallConfig {
    #[serde(default)]
    pub schema_version: Option<u64>,
    #[serde(default)]
    pub repo_root: Option<PathBuf>,
    #[serde(default)]
    pub repo_name: Option<String>,
    #[serde(default)]
    pub state_dir: Option<PathBuf>,
    #[serde(default)]
    pub storage_root: Option<PathBuf>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub database_path: Option<PathBuf>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub manifest_path: Option<PathBuf>,
    #[serde(default)]
    pub ontology_version: Option<String>,
    #[serde(default)]
    pub package_version: Option<String>,
    #[serde(default)]
    pub materialization: GraphInstallMaterializationConfig,
    #[serde(default)]
    pub refresh: GraphInstallRefreshConfig,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub agent_hooks: Option<GraphInstallAgentHooksConfig>,
    #[serde(default)]
    pub mcp: Option<GraphInstallMcpConfig>,
}

/// Persisted policy and ownership record for repository-local agent hooks.
///
/// This is deliberately additive to schema v3: older binaries deserialize
/// unknown fields away, while newer binaries treat a missing value as no
/// managed hooks installed.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub(crate) struct GraphInstallAgentHooksConfig {
    #[serde(default)]
    pub format_version: u64,
    #[serde(default)]
    pub policy: String,
    #[serde(default)]
    pub installed_clients: Vec<String>,
}

fn read_json_file(path: &Path) -> Result<serde_json::Value, String> {
    let text = fs::read_to_string(path)
        .map_err(|error| format!("failed to read JSON file {}: {error}", path.display()))?;
    serde_json::from_str(&text)
        .map_err(|error| format!("failed to parse JSON file {}: {error}", path.display()))
}

pub(crate) fn read_install_config(path: &Path) -> Result<GraphInstallConfig, String> {
    let value = read_json_file(path)?;
    let config: GraphInstallConfig = serde_json::from_value(value).map_err(|error| {
        format!(
            "failed to decode install config {}: {error}",
            path.display()
        )
    })?;
    if config.refresh.reconcile_interval_ms == 0 {
        return Err(format!(
            "install config {} refresh.reconcile_interval_ms must be positive",
            path.display()
        ));
    }
    Ok(config)
}

pub(crate) fn read_selected_install_config(
    selector: &RepoSelector,
) -> Result<Option<GraphInstallConfig>, String> {
    let selector = bind_repo_selector(selector)?;
    let repo_root = selector
        .repo_root
        .ok_or_else(|| "repository selector did not resolve a repository root".to_string())?;
    let config_path = selector
        .config_path
        .clone()
        .unwrap_or_else(|| RepoPaths::derive(&repo_root).config_path);
    if config_path.exists() {
        read_install_config(&config_path).map(Some)
    } else {
        Ok(None)
    }
}
