use crate::storage::locks::{FileIdentity, FixedControlError, RootedDirectory};
use crate::storage::maintenance::collection::budget::CleanupMemory;

use super::super::{queue::WriteQueue, Transport};
use super::{files, frames, recovery, reservation};

impl Transport {
    pub(in crate::storage::maintenance::lifecycle::workspace_gate) fn prepare(
        root: &RootedDirectory,
        scope: (FileIdentity, FileIdentity, [u8; 32], FileIdentity),
        startup: FileIdentity,
        memory: &CleanupMemory,
    ) -> Result<Self, FixedControlError> {
        let bytes = reservation::reserve(memory)?;
        let files = files::open(root, scope, startup)?;
        let images = frames::read(&files)?;
        let current = recovery::select(&images, &scope.2)?;

        let state = recovery::state(current.slot)?;
        let mut result = Self {
            binding: files.binding,
            source: images.source,
            commit: current.fact,
            state,
            writes: WriteQueue::new(bytes),
            recovery_end: 0,
            remove_end: 0,
        };
        current.stage(&mut result.writes, &result.binding.incarnation)?;
        result.recovery_end = result.writes.count;
        Ok(result)
    }
}
