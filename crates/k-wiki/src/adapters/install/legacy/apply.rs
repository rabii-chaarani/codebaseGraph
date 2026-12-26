use super::*;
pub(in crate::adapters::install) fn apply_legacy_migration(
    migration: LegacyMigration,
    descriptor: &McpServerDescriptor,
    dry_run: bool,
) -> Result<Option<serde_json::Value>, String> {
    let result = match migration {
        LegacyMigration::None => return Ok(None),
        LegacyMigration::Remove { target } => remove_mcp_server(
            DEFAULT_SERVER_NAME,
            &McpClientRemovalOptions { target, dry_run },
        )
        .map(|mut result| {
            result["effective_action"] = json!("removed");
            result
        }),
        LegacyMigration::Rename {
            target,
            destination_name,
        } => rename(target, destination_name, dry_run),
    };
    result
        .map(Some)
        .map_err(|error| failure(descriptor, dry_run, error))
}
fn rename(
    target: ResolvedMcpTarget,
    destination_name: String,
    dry_run: bool,
) -> Result<serde_json::Value, String> {
    rename_mcp_server(
        DEFAULT_SERVER_NAME,
        &destination_name,
        &McpClientRenameOptions { target, dry_run },
    )
    .map(|mut result| {
        result["effective_action"] = json!("renamed");
        result["preserved_as"] = json!(destination_name);
        result
    })
}
fn failure(descriptor: &McpServerDescriptor, dry_run: bool, error: String) -> String {
    if dry_run {
        format!(
                "dry run could not inspect the shared legacy `{DEFAULT_SERVER_NAME}` registration: {error}. No files were changed"
            )
    } else {
        format!(
                "partial migration: installed `{}` but failed to preserve the shared legacy `{DEFAULT_SERVER_NAME}` registration: {error}. The new registration was kept and not rolled back",
                descriptor.name
            )
    }
}
pub(super) fn preserve(
    shared_target: ResolvedMcpTarget,
    legacy_bundle: &Path,
) -> Result<LegacyMigration, String> {
    let legacy_repository = legacy_bundle.parent().ok_or_else(|| {
        "legacy k-wiki bundle does not have a repository parent directory".to_string()
    })?;
    let destination_name = naming::shared_name(legacy_repository);
    rename_mcp_server(
        DEFAULT_SERVER_NAME,
        &destination_name,
        &McpClientRenameOptions {
            target: shared_target.clone(),
            dry_run: true,
        },
    )?;
    Ok(LegacyMigration::Rename {
        target: shared_target,
        destination_name,
    })
}
