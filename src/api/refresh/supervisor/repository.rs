use super::RefreshSupervisor;
use crate::api::context::RepoRuntime;
use crate::api::context::RepositoryIdentity;
use crate::api::contracts::RepoSelector;
use crate::api::refresh::config::resolve_service_config;
use crate::api::refresh::config::RefreshServiceConfig;
use crate::api::refresh::destination::resolve_refresh_runtime;
use crate::api::refresh::state::RefreshState;
use std::sync::Arc;

impl<'a> RefreshSupervisor<'a> {
    pub(super) fn new(state: &'a Arc<RefreshState>) -> Self {
        Self {
            state,
            identity: None,
            retry_delay: Self::RETRY.initial_delay,
            blocked_delay: Self::BLOCKED.initial_delay,
        }
    }

    pub(super) fn prepare_attempt(
        &mut self,
        selector: &RepoSelector,
        config: RefreshServiceConfig,
    ) -> Result<(RepoRuntime, RefreshServiceConfig), (&'static str, String)> {
        let identity = match &mut self.identity {
            Some(identity) => identity,
            slot @ None => slot.insert(
                RepositoryIdentity::capture(selector).map_err(|error| ("identity", error))?,
            ),
        };
        identity.validate().map_err(|error| ("identity", error))?;
        let runtime = resolve_refresh_runtime(selector).map_err(|error| ("config", error))?;
        self.state.set_effective_root(runtime.repo_root.clone());
        let config = resolve_service_config(&runtime, config).map_err(|error| ("config", error))?;
        self.state.set_reconcile_interval(config.reconcile_interval);
        self.state.set_execution_settings(config);
        Ok((runtime, config))
    }
}
