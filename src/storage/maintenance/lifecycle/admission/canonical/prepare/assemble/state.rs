use super::super::{directories::Directories, resources::Resources, seals::Seals};
use crate::storage::maintenance::lifecycle::admission::{
    BoundConfiguration, PreparedCanonical, PreparedEpoch,
};

pub(super) fn prepared(
    epoch: PreparedEpoch,
    binding: BoundConfiguration,
    seals: Seals,
    paths: Directories,
    resources: Resources,
) -> PreparedCanonical {
    PreparedCanonical {
        epoch,
        binding,
        repository: paths.repository,
        state: paths.state,
        locks: seals.locks.entries,
        selector_index: seals.locks.count,
        root: paths.root,
        destination: seals.destination,
        publisher_binding: seals.publisher_binding,
        origin: seals.origin,
        workers: paths.registries.workers,
        phases: paths.registries.phases,
        worker_state: paths.registries.worker_state,
        direct: paths.registries.direct,
        read: resources.read,
        scratch: resources.scratch,
        directory_scratch: [0; 4096],
        _floor: resources.floor,
    }
}
