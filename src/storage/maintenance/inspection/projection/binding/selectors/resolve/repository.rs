use super::{ConfigPaths, Path};
use {
    crate::storage::inventory::real_path, crate::storage::inventory::same_physical_path,
    crate::storage::inventory::MaintenanceTarget,
    crate::storage::maintenance::inspection::projection::ConfigField,
    crate::storage::maintenance::inspection::projection::ProjectionFailure,
};

pub(in crate::storage::maintenance::inspection::projection::binding::selectors) fn verify(
    path: &ConfigPaths<'_>,
    target: &MaintenanceTarget,
    default_config: &Path,
) -> Result<(), ProjectionFailure> {
    match path.field(ConfigField::Repository)? {
        Some(repository)
            if real_path(&repository)
                && same_physical_path(&repository, &target.repository_root) =>
        {
            Ok(())
        }
        None if path.config_file == default_config => Ok(()),
        _ => Err(ProjectionFailure::InvalidObject),
    }
}
