use crate::api::{
    context::RepoRuntime,
    contracts::RepoSelector,
    materialization::{MaterializationIntent, MaterializeOptions},
    refresh::{
        config::RefreshServiceConfig, execution::RefreshExecutionPlan, filter::WatchEventFilter,
    },
};
use std::sync::Arc;

pub(super) fn prepare_leader_execution(
    runtime: &RepoRuntime,
    selector: RepoSelector,
    config: RefreshServiceConfig,
) -> Result<(RefreshExecutionPlan, Arc<WatchEventFilter>), String> {
    let options = leader_materialization_options(runtime, config);
    let execution = RefreshExecutionPlan::new(selector, options.clone())?;
    let filter = Arc::new(WatchEventFilter::from_options(
        &runtime.repo_root,
        &options,
    )?);
    Ok((execution, filter))
}

fn leader_materialization_options(
    runtime: &RepoRuntime,
    config: RefreshServiceConfig,
) -> MaterializeOptions {
    MaterializeOptions {
        mode: "changed".to_string(),
        include_fts: config.include_fts,
        use_git: false,
        spill_chunk_mib: Some(config.spill_chunk_mib),
        max_parallelism: Some(config.max_parallelism),
        intent: MaterializationIntent::Refresh,
        ..MaterializeOptions::for_runtime(runtime)
    }
}
