mod pins;
mod state;

use crate::storage::locks::{FixedControlError, FixedFileStamp, RootedDirectory};
use std::fs::File;
use std::path::PathBuf;
use {
    crate::storage::maintenance::legacy::guard::SourceCreationCapsule,
    crate::storage::maintenance::legacy::guard::SOURCE_CAPSULE_BYTES,
};

pub(super) struct Capture {
    pub(super) state: File,
    pub(super) gate: File,
    pub(super) owner: File,
    pub(super) state_stamp: FixedFileStamp,
    pub(super) gate_stamp: FixedFileStamp,
    pub(super) owner_stamp: FixedFileStamp,
}

pub(super) fn read(
    root: &RootedDirectory,
    paths: &[PathBuf; 3],
    capsule: &SourceCreationCapsule,
    image: &[u8; SOURCE_CAPSULE_BYTES],
) -> Result<Option<Capture>, FixedControlError> {
    let Some(state) = state::open(root, &paths[1])? else {
        return Ok(None);
    };
    let stamp = state::verify(root, &state, capsule, image)?;
    pins::read(root, paths, state, stamp).map(Some)
}
