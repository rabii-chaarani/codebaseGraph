use super::*;
pub(in crate::adapters::install) fn plan_legacy_migration(
    target: &ResolvedMcpTarget,
    descriptor: &McpServerDescriptor,
) -> Result<LegacyMigration, String> {
    if target.locality == McpTargetLocality::Manual {
        return Ok(LegacyMigration::None);
    }
    let shared_target = if target.locality == McpTargetLocality::Shared {
        target.clone()
    } else {
        let Some(shared_target) = target::shared_cleanup_target(target, descriptor)? else {
            return Ok(LegacyMigration::None);
        };
        shared_target
    };
    let Some(legacy) = inspect_mcp_server(DEFAULT_SERVER_NAME, &shared_target)? else {
        return Ok(LegacyMigration::None);
    };
    let legacy_bundle = configured_bundle_path(&legacy.args)?;
    let current_bundle = configured_bundle_path(&descriptor.args)?;
    if legacy_bundle == current_bundle {
        return Ok(LegacyMigration::Remove {
            target: shared_target,
        });
    }

    apply::preserve(shared_target, &legacy_bundle)
}
