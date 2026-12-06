use std::path::Path;

use super::failure::WalkError;
use crate::storage::inventory::MaintenanceTarget;
use crate::storage::maintenance::collection::budget::CleanupMemory;
use crate::storage::maintenance::lifecycle::generations::discovery::feed::CandidateSink;
use crate::storage::maintenance::lifecycle::generations::discovery::report::GenerationReport;

use super::walk;

mod open;
mod recheck;
mod setup;

pub(super) fn discover(
    target: &MaintenanceTarget,
    path: &Path,
    memory: &CleanupMemory,
    cancel: &dyn Fn() -> bool,
    emit: &mut CandidateSink<'_>,
) -> Result<GenerationReport, WalkError> {
    let (origin_scope, mut binding) = setup::capture(target, path, memory)?;
    let root = open::root(path)?;
    let opened = open::scan(&root)?;
    let report = walk::discover(
        &opened.generations,
        root.identity(),
        (&opened.generation, opened.generation_len),
        origin_scope,
        cancel,
        emit,
    )?;
    recheck::verify(&root, opened.current, &mut binding, cancel)?;
    Ok(report.finish())
}
