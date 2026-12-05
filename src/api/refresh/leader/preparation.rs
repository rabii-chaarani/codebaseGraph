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
        source_root: Some(runtime.repo_root.clone()),
        config: runtime.config_path.clone(),
        db: Some(runtime.db_path.clone()),
        manifest: Some(runtime.manifest_path.clone()),
        storage_root: runtime.storage_root.clone(),
        mode: "changed".to_string(),
        include_fts: config.include_fts,
        use_git: false,
        spill_chunk_mib: Some(config.spill_chunk_mib),
        max_parallelism: Some(config.max_parallelism),
        intent: MaterializationIntent::Refresh,
        ..MaterializeOptions::default()
    }
}
