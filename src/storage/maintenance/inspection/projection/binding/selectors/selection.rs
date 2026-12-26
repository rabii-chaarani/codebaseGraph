mod defaults;

use super::{configured, reserve, resolve::ConfigPaths, Selectors};
use {
    crate::storage::inventory::MaintenanceTarget,
    crate::storage::maintenance::collection::budget::CleanupMemory,
    crate::storage::maintenance::inspection::projection::binding::input::BindingInput,
    crate::storage::maintenance::inspection::projection::project_config,
    crate::storage::maintenance::inspection::projection::ProjectionFailure,
};

pub(in crate::storage::maintenance::inspection::projection::binding) fn read(
    target: &MaintenanceTarget,
    input: &mut BindingInput,
    memory: &CleanupMemory,
) -> Result<Selectors, ProjectionFailure> {
    let mut selected = defaults::for_target(target, &input.conventional);
    if let Some(file) = input.file.take() {
        let projection = project_config(&file, memory)?;
        selected.charge = Some(reserve::paths(&projection, memory)?);
        selected.stamp = Some(*projection.source());
        let paths = ConfigPaths {
            file: &file,
            projection: &projection,
            config_file: &input.config_path,
            memory,
        };
        configured::apply(
            &mut selected,
            target,
            &paths,
            &input.default_config,
            &mut input.scratch,
        )?;
    }
    Ok(selected)
}
