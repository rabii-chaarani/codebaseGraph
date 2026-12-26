mod config;
mod resource;

use super::BoundConfiguration;
use std::fs::File;
use std::path::PathBuf;
use {
    crate::storage::inventory::MaintenanceTarget, crate::storage::locks::FixedControlScratch,
    crate::storage::maintenance::collection::budget::CleanupMemory,
    crate::storage::maintenance::collection::budget::MemoryReservation,
    crate::storage::maintenance::inspection::projection::ProjectionFailure,
};

pub(super) struct BindingInput {
    pub(super) conventional: PathBuf,
    pub(super) config_path: PathBuf,
    pub(super) default_config: PathBuf,
    pub(super) scratch: FixedControlScratch,
    pub(super) file: Option<File>,
    pub(super) paths: MemoryReservation,
}

pub(super) fn prepare(
    target: &MaintenanceTarget,
    memory: &CleanupMemory,
) -> Result<BindingInput, ProjectionFailure> {
    let paths = resource::reserve(target, memory)?;
    let conventional = config::checked_root(target)?;
    let default_config = conventional.join("config.json");
    let config_path = target
        .config_path
        .as_ref()
        .unwrap_or(&default_config)
        .clone();
    let mut scratch =
        FixedControlScratch::new(memory.reserve(FixedControlScratch::required_bytes())?)
            .map_err(|_| ProjectionFailure::Changed)?;
    let file = config::open(&config_path, target.config_path.is_none(), &mut scratch)?;
    Ok(BindingInput {
        conventional,
        config_path,
        default_config,
        scratch,
        file,
        paths,
    })
}
