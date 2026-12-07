use crate::storage::locks::{FixedLockedFile, RootedDirectory};

mod open;
mod replay;
mod selector;
mod verify;

pub(super) use open::open;

pub(super) struct ParentControls {
    pub(super) selector: FixedLockedFile,
    pub(super) root: RootedDirectory,
}
