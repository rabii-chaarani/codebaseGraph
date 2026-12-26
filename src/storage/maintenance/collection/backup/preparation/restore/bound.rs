use crate::storage::maintenance::collection::backup::{
    BackupAddress, File, MemoryBox, RestoreControl, RootedDirectory,
};

use super::Request;

mod control;
mod handles;
mod open;

pub(super) use open::open;

pub(super) struct Bound {
    pub(super) control: MemoryBox<RestoreControl>,
    pub(super) address: BackupAddress,
    pub(super) root: RootedDirectory,
    pub(super) shard: RootedDirectory,
    pub(super) database: File,
    pub(super) manifest: File,
}
