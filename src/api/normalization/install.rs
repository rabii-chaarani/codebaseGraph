use super::*;
pub(super) fn normalize_lifecycle(request: &mut RepositoryLifecycleRequest) {
    request.action = request.action.trim().to_string();
    default_string(&mut request.mode, DEFAULT_MATERIALIZATION_MODE);
    request.mcp_client = normalized_optional_string(request.mcp_client.take());
    request.agent_hooks = normalize_agent_hooks_selection(&request.agent_hooks);
    request.instructions_target = normalized_optional_string(request.instructions_target.take());
}

pub(super) fn normalize_mcp_install(request: &mut McpInstallRequest) {
    request.client = request.client.trim().to_ascii_lowercase();
    request.scope = request.scope.trim().to_ascii_lowercase();
    request.agent_hooks = normalize_agent_hooks_selection(&request.agent_hooks);
    request.name = normalized_optional_string(request.name.take());
    request.client_config_path = request
        .client_config_path
        .take()
        .map(|path| expand_path(&path.to_string_lossy()));
    request.repo.repo_root = request
        .repo
        .repo_root
        .take()
        .map(|path| expand_path(&path.to_string_lossy()));
    request.repo.config_path = request
        .repo
        .config_path
        .take()
        .map(|path| expand_path(&path.to_string_lossy()));
}
