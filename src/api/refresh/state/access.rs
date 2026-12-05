use super::{RefreshCancellation, RefreshMaintenance, RefreshState};
use crate::api::refresh::config::RefreshServiceConfig;
use crate::api::refresh::status::RefreshStatus;
use std::path::PathBuf;
use std::sync::Mutex;
use std::time::Duration;

impl RefreshState {
    #[cfg(test)]
    pub(crate) fn with_config(config: RefreshServiceConfig) -> Self {
        Self::with_cancellation(config, RefreshCancellation::default(), None)
    }

    pub(in crate::api::refresh) fn with_cancellation(
        config: RefreshServiceConfig,
        cancellation: RefreshCancellation,
        maintenance: Option<RefreshMaintenance>,
    ) -> Self {
        Self {
            status: Mutex::new(RefreshStatus::starting(config)),
            cancellation,
            maintenance: Mutex::new(maintenance),
        }
    }

    pub(crate) fn snapshot(&self) -> RefreshStatus {
        self.status
            .lock()
            .map(|status| status.clone())
            .unwrap_or_else(|_| RefreshStatus::poisoned())
    }

    pub(crate) fn as_json(&self) -> serde_json::Value {
        self.snapshot().as_json()
    }

    #[cfg(test)]
    pub(in crate::api::refresh) fn status_is_unlocked(&self) -> bool {
        self.status.try_lock().is_ok()
    }

    pub(super) fn update(&self, apply: impl FnOnce(&mut RefreshStatus)) {
        if let Ok(mut status) = self.status.lock() {
            apply(&mut status);
        }
    }

    /// Record the source root selected by the refresh runtime.
    pub(crate) fn set_effective_root(&self, root: PathBuf) {
        self.update(|status| {
            status.effective_root = Some(root);
        });
    }

    pub(crate) fn set_reconcile_interval(&self, interval: Duration) {
        self.update(|status| {
            status.reconcile_interval_ms = interval.as_millis().min(u128::from(u64::MAX)) as u64;
        });
    }

    pub(crate) fn set_execution_settings(&self, config: RefreshServiceConfig) {
        self.update(|status| {
            status.execution_settings.spill_chunk_mib = config.spill_chunk_mib;
            status.execution_settings.max_parallelism = config.max_parallelism;
        });
    }
}
