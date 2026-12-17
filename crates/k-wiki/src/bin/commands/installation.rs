use super::*;
pub(super) fn initialize(repo_root: Option<PathBuf>) -> Result<TransportPayload, TransportError> {
    let repo_root = repo_root.unwrap_or_else(|| PathBuf::from("."));
    let outcome = install::install_repository(&repo_root)
        .map_err(|message| TransportError::new("installation_failed", message))?;
    let (verb, state_root, bundle_root) = match outcome {
        install::InstallOutcome::Initialized {
            state_root,
            bundle_root,
        } => ("initialized", state_root, bundle_root),
        install::InstallOutcome::AlreadyInitialized {
            state_root,
            bundle_root,
        } => ("already initialized", state_root, bundle_root),
    };
    Ok(TransportPayload::text(format!(
        "k-wiki repository state {verb} at {}; source bundle: {}.",
        state_root.display(),
        bundle_root.display()
    )))
}
pub(super) fn register(
    request: install::McpInstallRequest,
) -> Result<TransportPayload, TransportError> {
    let payload = install::install_mcp_client(request)
        .map_err(|message| TransportError::new("mcp_installation_failed", message))?;
    if install::has_partial_migration_failure(&payload) {
        return Err(TransportError::new(
                    "mcp_installation_partial_migration",
                    "the repository-local registration was installed, but legacy migration did not complete",
                )
                .with_details(payload));
    }
    if install::has_verification_failure(&payload) {
        return Err(TransportError::new(
            "mcp_installation_unverified",
            "k-wiki MCP registration was installed but runtime verification failed",
        )
        .with_details(payload));
    }
    Ok(TransportPayload::structured(
        "k-wiki MCP client registration completed",
        payload,
    ))
}
