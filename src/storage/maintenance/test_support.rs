use crate::storage::inventory::{measurement, MaintenanceTarget};
use {
    crate::storage::maintenance::collection::budget::CleanupMemory,
    crate::storage::maintenance::collection::budget::ResourceLimit,
};

pub(crate) fn observe_bytes_for_test(
    target: &MaintenanceTarget,
    memory: &CleanupMemory,
    cancel: &dyn Fn() -> bool,
) -> Result<
    (
        crate::protocol::MaintenanceByteBucket,
        crate::protocol::MaintenanceByteBucket,
        bool,
        bool,
        crate::protocol::MaintenanceByteBucket,
        crate::protocol::MaintenanceByteBucket,
    ),
    ResourceLimit,
> {
    let observation = measurement::observe(target, memory, cancel)?;
    let bucket = |value: measurement::Bucket| crate::protocol::MaintenanceByteBucket {
        logical_bytes: value.logical,
        allocated_bytes: value.allocated,
    };
    Ok((
        bucket(observation.categories[0]),
        bucket(observation.categories[1]),
        observation.complete,
        observation.references_complete,
        bucket(observation.unknown),
        bucket(observation.deferred),
    ))
}
