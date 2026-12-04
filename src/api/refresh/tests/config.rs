use super::{
    merge_install_config, GraphInstallConfig, RefreshConfigOverrides, RefreshServiceConfig,
};
use crate::api::context::{GraphRefreshBackend, GraphRefreshPolicy};
use std::time::Duration;

#[test]
fn config_reload_updates_only_values_without_explicit_overrides() {
    let mut install = GraphInstallConfig::default();
    install.refresh.policy = GraphRefreshPolicy::Off;
    install.refresh.backend = GraphRefreshBackend::Poll;
    install.refresh.reconcile_interval_ms = 12_000;
    install.materialization.include_fts = false;
    install.materialization.spill_chunk_mib = 64;
    install.materialization.max_parallelism = 3;

    let configured = RefreshServiceConfig {
        backend: GraphRefreshBackend::Native,
        spill_chunk_mib: 16,
        explicit_overrides: RefreshConfigOverrides {
            backend: true,
            spill_chunk_mib: true,
            ..RefreshConfigOverrides::default()
        },
        ..RefreshServiceConfig::default()
    };
    let merged = merge_install_config(configured, &install);
    assert_eq!(merged.policy, GraphRefreshPolicy::Off);
    assert_eq!(merged.backend, GraphRefreshBackend::Native);
    assert_eq!(merged.reconcile_interval, Duration::from_secs(12));
    assert!(!merged.include_fts);
    assert_eq!(merged.spill_chunk_mib, 16);
    assert_eq!(merged.max_parallelism, 3);
    assert_eq!(merged.explicit_overrides, configured.explicit_overrides);
}
