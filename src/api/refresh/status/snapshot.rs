use super::{RefreshBuildStatus, RefreshExecutionSettings, RefreshStatus};
use crate::api::refresh::config::RefreshServiceConfig;
use crate::api::refresh::state::clock::unix_ms;
use serde_json::json;

const DEFAULT_EXECUTION_SETTINGS: RefreshExecutionSettings = RefreshExecutionSettings {
    spill_chunk_mib: crate::api::context::DEFAULT_SPILL_CHUNK_MIB,
    max_parallelism: crate::api::context::DEFAULT_MAX_PARALLELISM,
};

impl Default for RefreshStatus {
    fn default() -> Self {
        Self {
            enabled: true,
            task_alive: true,
            state: "starting".to_string(),
            role: "starting".to_string(),
            leader_pid: None,
            worker_pid: None,
            backend: "starting".to_string(),
            effective_root: None,
            refreshing: false,
            pending: false,
            last_refresh_unix_ms: None,
            last_successful_reconciliation_unix_ms: None,
            oldest_pending_unix_ms: None,
            next_retry_unix_ms: None,
            reconcile_interval_ms: crate::api::context::DEFAULT_RECONCILE_INTERVAL_MS,
            dirty_epoch: 0,
            reconciled_epoch: 0,
            last_error: None,
            last_error_count: 0,
            last_retry_unix_ms: None,
            build: RefreshBuildStatus::default(),
            execution_settings: DEFAULT_EXECUTION_SETTINGS,
            refreshing_epoch: 0,
            blocked_retry_count: 0,
        }
    }
}

impl RefreshStatus {
    pub(in crate::api::refresh) fn starting(config: RefreshServiceConfig) -> Self {
        Self {
            execution_settings: RefreshExecutionSettings {
                spill_chunk_mib: config.spill_chunk_mib,
                max_parallelism: config.max_parallelism,
            },
            reconcile_interval_ms: config
                .reconcile_interval
                .as_millis()
                .min(u128::from(u64::MAX)) as u64,
            ..Self::default()
        }
    }

    pub(in crate::api::refresh) fn as_json(&self) -> serde_json::Value {
        json!(self)
    }

    pub(in crate::api::refresh) fn poisoned() -> Self {
        Self {
            enabled: false,
            task_alive: false,
            state: "stopped".to_string(),
            role: "failed".to_string(),
            backend: "failed".to_string(),
            pending: true,
            oldest_pending_unix_ms: Some(unix_ms()),
            reconcile_interval_ms: 0,
            last_error: Some("refresh status lock poisoned".to_string()),
            last_error_count: 1,
            execution_settings: RefreshExecutionSettings::default(),
            ..Self::default()
        }
    }
}
