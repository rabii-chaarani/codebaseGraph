use crate::api::context::{
    read_install_config, GraphInstallConfig, GraphRefreshBackend, GraphRefreshPolicy, RepoRuntime,
    DEFAULT_MAX_PARALLELISM, DEFAULT_RECONCILE_INTERVAL_MS, DEFAULT_SPILL_CHUNK_MIB,
};
use std::time::Duration;

#[derive(Clone, Copy, Debug)]
pub(crate) struct RefreshServiceConfig {
    pub(crate) policy: GraphRefreshPolicy,
    pub(crate) include_fts: bool,
    pub(crate) spill_chunk_mib: u64,
    pub(crate) max_parallelism: usize,
    pub(crate) backend: GraphRefreshBackend,
    pub(crate) reconcile_interval: Duration,
    pub(crate) explicit_overrides: RefreshConfigOverrides,
}

/// Values supplied by a caller should remain stable while install-config
/// values are reloaded between supervised attempts.  The mask keeps that
/// distinction private to the refresh service without changing public API
/// request types.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct RefreshConfigOverrides {
    pub(crate) policy: bool,
    pub(crate) include_fts: bool,
    pub(crate) spill_chunk_mib: bool,
    pub(crate) max_parallelism: bool,
    pub(crate) backend: bool,
    pub(crate) reconcile_interval: bool,
}

const DEFAULT_REFRESH_CONFIG: RefreshServiceConfig = RefreshServiceConfig {
    policy: GraphRefreshPolicy::Leader,
    include_fts: true,
    spill_chunk_mib: DEFAULT_SPILL_CHUNK_MIB,
    max_parallelism: DEFAULT_MAX_PARALLELISM,
    backend: GraphRefreshBackend::Auto,
    reconcile_interval: Duration::from_millis(DEFAULT_RECONCILE_INTERVAL_MS),
    explicit_overrides: RefreshConfigOverrides {
        policy: false,
        include_fts: false,
        spill_chunk_mib: false,
        max_parallelism: false,
        backend: false,
        reconcile_interval: false,
    },
};

impl Default for RefreshServiceConfig {
    fn default() -> Self {
        DEFAULT_REFRESH_CONFIG
    }
}

pub(super) fn resolve_service_config(
    runtime: &RepoRuntime,
    configured: RefreshServiceConfig,
) -> Result<RefreshServiceConfig, String> {
    let Some(path) = runtime.config_path.as_deref().filter(|path| path.exists()) else {
        return Ok(configured);
    };
    read_install_config(path).map(|install| merge_install_config(configured, &install))
}

fn merge_install_config(
    mut config: RefreshServiceConfig,
    install: &GraphInstallConfig,
) -> RefreshServiceConfig {
    let mask = config.explicit_overrides;
    let refresh = &install.refresh;
    let build = &install.materialization;
    config.policy = prefer_override(mask.policy, config.policy, refresh.policy);
    config.backend = prefer_override(mask.backend, config.backend, refresh.backend);
    config.include_fts = prefer_override(mask.include_fts, config.include_fts, build.include_fts);
    config.spill_chunk_mib = prefer_override(
        mask.spill_chunk_mib,
        config.spill_chunk_mib,
        build.spill_chunk_mib,
    );
    config.max_parallelism = prefer_override(
        mask.max_parallelism,
        config.max_parallelism,
        build.max_parallelism,
    );
    config.reconcile_interval = prefer_override(
        mask.reconcile_interval,
        config.reconcile_interval,
        Duration::from_millis(refresh.reconcile_interval_ms),
    );
    config
}

fn prefer_override<T>(is_explicit: bool, configured: T, installed: T) -> T {
    if is_explicit {
        configured
    } else {
        installed
    }
}

pub(super) fn default_reconcile_interval() -> Duration {
    DEFAULT_REFRESH_CONFIG.reconcile_interval
}

#[cfg(test)]
#[path = "tests/config.rs"]
mod tests;
