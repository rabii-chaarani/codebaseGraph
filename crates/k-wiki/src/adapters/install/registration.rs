use super::*;
pub(super) fn install_single_mcp_client(
    repository_root: &Path,
    bundle_root: &Path,
    request: &McpInstallRequest,
    client: &str,
) -> Result<serde_json::Value, String> {
    let normalized_scope = request.scope.trim().to_ascii_lowercase();
    let probe_descriptor = build_descriptor(
        DEFAULT_SERVER_NAME.to_string(),
        bundle_root,
        repository_root,
    );
    let resolved = resolve_mcp_target(
        client,
        &normalized_scope,
        &probe_descriptor,
        request.client_config_path.clone(),
    )?;
    let server_name = resolve_server_name(request.name.as_deref(), &resolved, repository_root)?;
    let descriptor = build_descriptor(server_name.clone(), bundle_root, repository_root);
    let legacy_migration = plan_legacy_migration(&resolved, &descriptor)?;

    let options = options(request, client, normalized_scope, &resolved);
    let mut payload = manual::register(&resolved, &descriptor, &options)?;
    migrate(&mut payload, legacy_migration, &descriptor, request)?;
    Ok(payload)
}
fn migrate(
    payload: &mut serde_json::Value,
    legacy_migration: legacy::LegacyMigration,
    descriptor: &McpServerDescriptor,
    request: &McpInstallRequest,
) -> Result<(), String> {
    let migration_recovery = legacy_migration.recovery_payload(payload);
    let migration_result = apply_legacy_migration(legacy_migration, descriptor, request.dry_run);
    merge_legacy_migration_result(
        payload,
        migration_result,
        request.dry_run,
        migration_recovery,
    )
}

fn options(
    request: &McpInstallRequest,
    client: &str,
    scope: String,
    resolved: &ResolvedMcpTarget,
) -> McpClientInstallOptions {
    let legacy_server_names = if resolved.locality == McpTargetLocality::Manual {
        vec![DEFAULT_SERVER_NAME.to_string()]
    } else {
        Vec::new()
    };
    McpClientInstallOptions {
        client: client.to_owned(),
        scope,
        client_config_path: request.client_config_path.clone(),
        dry_run: request.dry_run,
        install_method: McpInstallMode::FileAdapter,
        existing_entry_policy: McpExistingEntryPolicy::RejectDifferent,
        legacy_server_names,
    }
}
mod manual;
