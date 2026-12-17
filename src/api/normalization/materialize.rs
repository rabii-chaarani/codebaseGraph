use super::*;
pub(super) fn normalize_materialization(request: &mut MaterializationRequest) {
    default_string(&mut request.mode, DEFAULT_MATERIALIZATION_MODE);
    request.source_root = normalized_optional_string(request.source_root.take());
    if request.repo.repo_root.is_none() {
        request.repo.repo_root = request.source_root.as_deref().map(std::path::PathBuf::from);
    }
    request.git_base = normalized_optional_string(request.git_base.take());
    normalize_paths(&mut request.candidate_paths);
}

pub(super) fn normalize_refresh(request: &mut RefreshRequest) {
    default_string(&mut request.mode, DEFAULT_MATERIALIZATION_MODE);
    normalize_paths(&mut request.paths);
}
