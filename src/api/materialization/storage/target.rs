use super::*;
pub(super) fn rebuild(options: &MaterializeOptions) -> bool {
    options.intent == MaterializationIntent::ExplicitBuild
        && options.mode == "full"
        && !options.plan_only
}
pub(in crate::api::materialization) fn prepare_storage_execution(
    options: &MaterializeOptions,
) -> Result<StorageExecution, String> {
    let selector = options.selector();
    let explicit_rebuild = rebuild(options);
    let mut runtime = if explicit_rebuild {
        crate::api::context::resolve_runtime_for_rebuild(&selector)
    } else {
        crate::api::context::resolve_runtime(&selector)
    }
    .map_err(|error| format!("failed to resolve materialization storage target: {error}"))?;
    runtime.active_read = None;
    runtime.direct_read = None;
    let managed_storage_root = options.storage_root.clone().or_else(|| {
        matches!(runtime.storage_mode, StorageMode::ManagedV2)
            .then(|| runtime.storage_root.clone())
            .flatten()
    });
    match managed_storage_root {
        Some(root) => managed::begin(root, options.intent),
        None => direct::begin(runtime, explicit_rebuild),
    }
}
