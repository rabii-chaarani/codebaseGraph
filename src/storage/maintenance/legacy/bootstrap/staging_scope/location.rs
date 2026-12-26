mod setup;

pub(super) use setup::prepare;

use crate::storage::locks::FixedControlScratch;
use crate::storage::maintenance::collection::budget::MemoryBox;
use std::fs::File;
use std::path::Path;

pub(super) struct PinnedDirectories<'a> {
    pub(super) repository: File,
    pub(super) staging: File,
    pub(super) root: File,
    pub(super) scratch: MemoryBox<FixedControlScratch>,
    pub(super) root_path: &'a Path,
    pub(super) staging_path: &'a Path,
}
