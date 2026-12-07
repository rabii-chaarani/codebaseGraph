mod admitted;
mod controls;
mod scratch;

pub(in crate::storage::maintenance::legacy::bootstrap) use scratch::boxed as source_observation_scratch_boxed;

use crate::storage::locks::FixedControlError;
pub(super) use admitted::Accepted;
use std::path::{Path, PathBuf};
use {
    crate::storage::maintenance::collection::budget::CleanupMemory,
    crate::storage::maintenance::collection::budget::MemoryBox,
};

#[inline(never)]
pub(in crate::storage::maintenance::legacy::bootstrap) fn accepted_source_observation(
    root_path: &Path,
    paths: &[PathBuf; 3],
    memory: &CleanupMemory,
) -> Result<Option<MemoryBox<Accepted>>, FixedControlError> {
    let _floor = memory.reserve(24576).map_err(FixedControlError::Resource)?;
    let mut scratch = scratch::boxed(memory)?;
    let Some(controls) = controls::open(root_path, paths, &mut scratch)? else {
        return Ok(None);
    };
    admitted::facts(&controls, memory)
}
