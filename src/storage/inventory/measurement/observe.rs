use crate::storage::inventory::{direct_geometry, MaintenanceTarget};
use {
    crate::storage::maintenance::collection::budget::CleanupMemory,
    crate::storage::maintenance::collection::budget::ResourceLimit,
};

use super::coherence::Coherence;
use super::statistics::Measurement;
use super::walker::Walker;

mod budget;
mod direct;
mod roots;

pub(crate) fn observe(
    target: &MaintenanceTarget,
    memory: &CleanupMemory,
    cancel: &dyn Fn() -> bool,
) -> Result<Measurement, ResourceLimit> {
    let _scratch = budget::reserve(target, memory)?;
    let artifacts = target
        .direct_pair
        .as_ref()
        .map(direct_geometry::artifact_root);
    let before = Coherence::start(target, memory);
    let mut walker = Walker::new(target, artifacts.as_deref(), memory, cancel)?;
    walker.observe_references(target);
    walker.observe_direct(target.direct_pair.as_ref(), artifacts.as_deref());
    walker.observe_roots(target);
    walker.measurement.complete &= before.is_current(target, memory);
    Ok(walker.finish())
}
