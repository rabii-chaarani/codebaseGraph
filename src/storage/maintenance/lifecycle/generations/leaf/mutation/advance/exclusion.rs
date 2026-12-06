use crate::storage::locks::{FixedLockedFile, RootedDirectory};

mod acquire;
pub(super) mod controls;

pub(super) struct LockedGeneration {
    pub(super) held: [FixedLockedFile; 3],
    pub(super) directory: RootedDirectory,
    _writer: FixedLockedFile,
    pub(super) root: RootedDirectory,
}
