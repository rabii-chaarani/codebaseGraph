pub(crate) use config::QueryExecution;
mod config;
mod identity;
mod runtime;
mod selector;

pub(crate) use config::{
    read_install_config, read_selected_install_config, GraphInstallAgentHooksConfig,
    GraphInstallConfig, GraphInstallMaterializationConfig, GraphInstallMcpConfig,
    GraphInstallRefreshConfig, GraphRefreshBackend, GraphRefreshPolicy, DEFAULT_MAX_PARALLELISM,
    DEFAULT_RECONCILE_INTERVAL_MS, DEFAULT_SPILL_CHUNK_MIB, INSTALL_CONFIG_SCHEMA_VERSION,
};
pub(crate) use identity::{resolve_identity_path, RepositoryIdentity};
pub(crate) use runtime::{resolve_runtime, resolve_runtime_for_rebuild, RepoRuntime};
pub(crate) use selector::{bind_repo_selector, resolve_repository_root, RepoPaths};

#[cfg(test)]
mod tests;
