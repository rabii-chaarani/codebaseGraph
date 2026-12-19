use super::model::LeaderWatch;
use crate::api::refresh::native::monitor::run_native_watch_until;
use crate::api::refresh::native::resources::NativeWatchResources;
use crate::api::refresh::poll::run_poll_watch_until_with_snapshot;
use crate::api::refresh::schedule::WatchLoopHooks;
use crate::api::refresh::snapshot::WatchFileSnapshot;
use crate::api::{context::GraphRefreshBackend, contracts::RefreshLoopConfig};
use std::time::Duration;

const LEADER_WATCH_CONFIG: RefreshLoopConfig = RefreshLoopConfig {
    poll_interval: Duration::from_millis(500),
    debounce: Duration::from_millis(250),
    max_wait: Duration::from_millis(1_000),
    max_iterations: None,
};

impl LeaderWatch<'_> {
    pub(super) fn start(&self, backend: GraphRefreshBackend) -> Result<(), String> {
        match backend {
            GraphRefreshBackend::Poll => self.start_poll(None),
            GraphRefreshBackend::Native => self.start_native(false),
            GraphRefreshBackend::Auto => self.start_native(true),
        }
    }

    pub(super) fn watch_native(&self, resources: NativeWatchResources) -> Result<(), String> {
        let state = self.service.state;
        run_native_watch_until(
            LEADER_WATCH_CONFIG,
            self.filter,
            resources,
            Some(self.reconcile_interval),
            WatchLoopHooks {
                should_stop: &|| state.is_stopping(),
                restart_on_config: true,
                before_refresh: &|batch| {
                    if batch.event_count == 0 && batch.has_changes() {
                        state.mark_dirty();
                    }
                },
                retry_delay: &|| self.service.retry_delay(),
            },
            &mut |batch| self.service.refresh_batch("native", batch),
        )
    }

    pub(super) fn watch_poll_with_snapshot(
        &self,
        previous_snapshot: WatchFileSnapshot,
    ) -> Result<(), String> {
        let state = self.service.state;
        run_poll_watch_until_with_snapshot(
            LEADER_WATCH_CONFIG,
            self.filter,
            Some(self.reconcile_interval),
            WatchLoopHooks {
                should_stop: &|| state.is_stopping(),
                restart_on_config: true,
                before_refresh: &|batch| {
                    if batch.has_changes() {
                        state.mark_dirty();
                    }
                },
                retry_delay: &|| self.service.retry_delay(),
            },
            &mut |batch| self.service.refresh_batch("poll", batch),
            previous_snapshot,
        )
    }
}
