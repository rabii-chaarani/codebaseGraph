use super::{refresh_election_delay, supervisor_wait, RefreshServiceExit, RefreshSupervisor};
use crate::api::context::GraphRefreshPolicy;
use crate::api::contracts::RepoSelector;
use crate::api::refresh::config::RefreshServiceConfig;
use crate::api::refresh::destination::acquire_refresh_lease;
use crate::api::refresh::leader::run_refresh_leader;

impl<'a> RefreshSupervisor<'a> {
    pub(super) fn attempt(
        &mut self,
        selector: &RepoSelector,
        config: RefreshServiceConfig,
    ) -> Result<Option<RefreshServiceExit>, (&'static str, String)> {
        let (runtime, config) = self.prepare_attempt(selector, config)?;
        if config.policy == GraphRefreshPolicy::Off {
            self.wait_policy_disabled();
            return Ok(None);
        }
        if let Err(error) = runtime.require_graph_write() {
            return Ok(Some(RefreshServiceExit::LegacyDisabled(error)));
        }
        let Some(lease) = acquire_refresh_lease(&runtime).map_err(|error| ("lock", error))? else {
            self.state.mark_standby();
            supervisor_wait(self.state, refresh_election_delay());
            return Ok(None);
        };
        self.state.mark_leader();
        let result = run_refresh_leader(selector.clone(), self.state, runtime, lease, config);
        self.finish_leader(result);
        Ok(None)
    }
}
