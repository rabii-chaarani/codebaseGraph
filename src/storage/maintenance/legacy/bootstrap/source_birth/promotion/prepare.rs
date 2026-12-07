mod assemble;
mod capture;

use super::PreparedPromotion;
use crate::storage::locks::{FixedControlError, RootedDirectory};
use std::path::PathBuf;
use {
    crate::storage::maintenance::collection::budget::CleanupMemory,
    crate::storage::maintenance::collection::budget::MemoryBox,
};
use {
    crate::storage::maintenance::legacy::guard::SourceCreationCapsule,
    crate::storage::maintenance::legacy::guard::SOURCE_CAPSULE_BYTES,
};

pub(in crate::storage::maintenance::legacy::bootstrap::source_birth) fn read(
    root: &RootedDirectory,
    paths: &[PathBuf; 3],
    capsule: &SourceCreationCapsule,
    capsule_image: &[u8; SOURCE_CAPSULE_BYTES],
    memory: &CleanupMemory,
) -> Result<Option<MemoryBox<PreparedPromotion>>, FixedControlError> {
    let Some(captured) = capture::read(root, paths, capsule, capsule_image)? else {
        return Ok(None);
    };
    assemble::boxed(captured, capsule, memory).map(Some)
}
