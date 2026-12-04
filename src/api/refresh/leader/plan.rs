use super::model::LeaderWatch;
use super::preparation::prepare_leader_execution;
use crate::api::context::RepoRuntime;
use crate::api::contracts::RepoSelector;
use crate::api::refresh::config::resolve_service_config;
use crate::api::refresh::config::RefreshServiceConfig;
use crate::api::refresh::service::RefreshServiceContext;
use crate::api::refresh::state::RefreshState;
use crate::storage::locks::RefreshLease;
use std::sync::Arc;

pub(in crate::api::refresh) fn run_refresh_leader(
    selector: RepoSelector,
    state: &Arc<RefreshState>,
    runtime: RepoRuntime,
    _lease: RefreshLease,
    config: RefreshServiceConfig,
) -> Result<(), String> {
    let config = resolve_service_config(&runtime, config)?;
    state.set_reconcile_interval(config.reconcile_interval);
    state.set_execution_settings(config);
    let (execution, filter) = prepare_leader_execution(&runtime, selector, config)?;
    let watch = LeaderWatch {
        service: RefreshServiceContext::new(state, &execution),
        filter: &filter,
        reconcile_interval: config.reconcile_interval,
    };
    watch.start(config.backend)
}
