mod choose;
mod frames;
mod pending;
mod ready;
mod restore;
mod scan;

use super::super::{
    stream, CleanupMemory, FixedControlError, LegacyClosedVersion, MaintenanceTarget,
};
use super::state::StagingJob;
use crate::storage::maintenance::lifecycle::admission::PreparedPrivateMetadata;

#[cfg(test)]
pub(in crate::storage::maintenance::legacy::engine) use choose::next_staging_payload as test_next_staging_payload;
pub(super) use ready::prepare_staging_projection;

struct Projection<'a> {
    target: &'a MaintenanceTarget,
    metadata: &'a PreparedPrivateMetadata,
    header: &'a stream::LegacyStreamHeader,
    original: LegacyClosedVersion,
    memory: &'a CleanupMemory,
    cancel: &'a dyn Fn() -> bool,
}
