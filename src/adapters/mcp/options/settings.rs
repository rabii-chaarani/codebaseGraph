use crate::api::context::{GraphInstallConfig, GraphRefreshBackend, GraphRefreshPolicy};
use crate::api::RefreshConfigOverrides;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct McpRuntimeSettings {
    pub(crate) refresh_policy: GraphRefreshPolicy,
    pub(crate) refresh_backend: GraphRefreshBackend,
    pub(crate) reconcile_interval_ms: u64,
    pub(crate) include_fts: bool,
    pub(crate) spill_chunk_mib: u64,
    pub(crate) max_parallelism: usize,
    pub(crate) explicit_overrides: RefreshConfigOverrides,
}

pub(super) fn settings_from_install_config(config: GraphInstallConfig) -> McpRuntimeSettings {
    McpRuntimeSettings {
        refresh_policy: config.refresh.policy,
        refresh_backend: config.refresh.backend,
        reconcile_interval_ms: config.refresh.reconcile_interval_ms,
        include_fts: config.materialization.include_fts,
        spill_chunk_mib: config.materialization.spill_chunk_mib,
        max_parallelism: config.materialization.max_parallelism,
        explicit_overrides: RefreshConfigOverrides::default(),
    }
}

pub(super) fn validate_runtime_settings(
    settings: McpRuntimeSettings,
) -> Result<McpRuntimeSettings, String> {
    if settings.spill_chunk_mib == 0 || settings.max_parallelism == 0 {
        return Err("MCP spill_chunk_mib and max_parallelism must be positive".into());
    }
    Ok(settings)
}
