use super::options::McpServeOptions;
use crate::api::context::GraphRefreshPolicy;
use crate::api::{CoordinatorCodebaseGraphApi, RefreshServiceConfig};

pub(in crate::adapters) fn start_configured_api(
    options: &McpServeOptions,
) -> Result<CoordinatorCodebaseGraphApi, String> {
    if crate::api::syntax_v6() {
        crate::api::syntax::check_selector(&options.repo_selector()).map_err(|e| e.message)?;
    }
    let settings = options.runtime_settings()?;
    let refresh = match settings.refresh_policy {
        GraphRefreshPolicy::Off => None,
        GraphRefreshPolicy::Leader => Some(RefreshServiceConfig {
            policy: settings.refresh_policy,
            include_fts: settings.include_fts,
            spill_chunk_mib: settings.spill_chunk_mib,
            max_parallelism: settings.max_parallelism,
            backend: settings.refresh_backend,
            reconcile_interval: std::time::Duration::from_millis(settings.reconcile_interval_ms),
            explicit_overrides: settings.explicit_overrides,
        }),
    };
    CoordinatorCodebaseGraphApi::connect(options.repo_selector(), refresh)
}
