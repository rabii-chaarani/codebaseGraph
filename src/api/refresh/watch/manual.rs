use super::{
    dispatch::watch_changes, observation::refresh_watch_summary,
    preparation::prepare_watch_execution,
};
use crate::api::{
    context::RepositoryIdentity,
    contracts::{MaterializationRequest, RefreshWatchConfig, RefreshWatchObserver},
    refresh::{destination::watch_destination, filter::WatchEventFilter},
};
use std::sync::Arc;

pub(crate) fn run_refresh_watch(
    request: &MaterializationRequest,
    config: RefreshWatchConfig,
    observer: &mut impl RefreshWatchObserver,
    after_attempt: &mut impl FnMut(&RepositoryIdentity),
) -> Result<(), String> {
    let (runtime, _lease) = watch_destination(&request.repo, config.once)?;
    let (execution, options) = prepare_watch_execution(request, &runtime)?;
    let mut complete_attempt = || after_attempt(execution.identity());
    if config.once {
        let response = execution.execute(Vec::new());
        complete_attempt();
        let response = response?;
        return observer.on_success(None, &refresh_watch_summary(&response), 0, 0);
    }
    let filter = Arc::new(WatchEventFilter::from_options(
        &runtime.repo_root,
        &options,
    )?);
    watch_changes(config, &filter, &execution, observer, &mut complete_attempt)
}
