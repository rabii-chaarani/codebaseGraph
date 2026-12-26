use super::{
    inspection::InspectedDirectories, Controls, PinnedDirectories, PreparedLegacyStagingScope,
    PreparedTargetBinding,
};
use {
    crate::storage::maintenance::collection::budget::MemoryBox,
    crate::storage::maintenance::collection::budget::MemoryReservation,
};

pub(super) fn build(
    dirs: PinnedDirectories<'_>,
    controls: Controls,
    inspected: InspectedDirectories,
    binding: MemoryBox<PreparedTargetBinding>,
    floor: MemoryReservation,
) -> PreparedLegacyStagingScope {
    PreparedLegacyStagingScope {
        coordination: controls.headers,
        publication: None,
        cohort_scope: controls.cohort_scope,
        root: dirs.root_path.to_owned(),
        staging: dirs.staging_path.to_owned(),
        enrollment_waiting: false,
        birth: None,
        observation: inspected.observation,
        paths: controls.paths,
        root_stamp: inspected.root,
        staging_stamp: inspected.staging,
        repository: inspected.repository,
        binding,
        nonce: controls.nonce,
        owner_nonce: controls.owner_nonce,
        job: controls.job,
        scratch: dirs.scratch,
        _floor: floor,
    }
}
