mod snapshot;

use super::{build, capture, PreparedSourceObservation};
use crate::storage::locks::FixedControlError;
use std::fs::File;
use std::path::{Path, PathBuf};
use {
    crate::storage::maintenance::collection::budget::CleanupMemory,
    crate::storage::maintenance::collection::budget::MemoryBox,
};

impl PreparedSourceObservation {
    pub(in crate::storage::maintenance::legacy::bootstrap) fn read(
        root_path: &Path,
        paths: &[PathBuf; 3],
        held_owner: Option<&File>,
        memory: &CleanupMemory,
    ) -> Result<Option<MemoryBox<Self>>, FixedControlError> {
        let floor = memory
            .reserve(std::mem::size_of::<Self>() * 2 + 16384)
            .map_err(FixedControlError::Resource)?;
        let Some(capture) = capture::open(root_path, paths)? else {
            return Ok(None);
        };
        let Some((data, headers)) = snapshot::read(&capture, held_owner, memory)? else {
            return Ok(None);
        };
        build::boxed(data, capture.pins, headers, floor, memory).map(Some)
    }
}
