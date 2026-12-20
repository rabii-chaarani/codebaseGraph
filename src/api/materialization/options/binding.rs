use super::*;
impl MaterializeOptions {
    pub(crate) fn for_runtime(runtime: &RepoRuntime) -> Self {
        Self {
            source_root: Some(runtime.repo_root.clone()),
            config: runtime.config_path.clone(),
            db: Some(runtime.db_path.clone()),
            manifest: Some(runtime.manifest_path.clone()),
            storage_root: runtime.storage_root.clone(),
            ..Self::default()
        }
    }

    pub(crate) fn from_request(
        request: &MaterializationRequest,
        runtime: &RepoRuntime,
        plan_only: bool,
    ) -> Self {
        Self {
            native_request: request.native_request_path.clone(),
            native_request_unbound: standalone(request, runtime),
            mode: request.mode.clone(),
            include_fts: request.include_fts,
            use_git: request.use_git,
            git_diff: request.git_diff,
            git_base: request.git_base.clone(),
            include_patterns: request.include_patterns.clone(),
            exclude_patterns: request.exclude_patterns.clone(),
            candidate_paths: request.candidate_paths.clone(),
            parallel: request.parallel,
            spill_chunk_mib: request.spill_chunk_mib,
            max_parallelism: request.max_parallelism,
            progress: request.progress,
            plan_only,
            ..Self::for_runtime(runtime)
        }
    }
}
fn standalone(request: &MaterializationRequest, runtime: &RepoRuntime) -> bool {
    request.native_request_path.is_some()
        && matches!(&runtime.storage_mode, &StorageMode::Direct)
        && request.repo.repo_root.is_none()
        && request.repo.config_path.is_none()
        && request.source_root.is_none()
}
