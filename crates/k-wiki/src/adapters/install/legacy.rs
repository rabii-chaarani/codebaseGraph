use super::*;
mod apply;
mod path;
mod plan;
mod recovery;
mod target;
pub(super) use apply::apply_legacy_migration;
pub(super) use path::configured_bundle_path;
pub(super) use plan::plan_legacy_migration;
pub(super) use recovery::merge_legacy_migration_result;
pub(super) enum LegacyMigration {
    None,
    Remove {
        target: ResolvedMcpTarget,
    },
    Rename {
        target: ResolvedMcpTarget,
        destination_name: String,
    },
}
