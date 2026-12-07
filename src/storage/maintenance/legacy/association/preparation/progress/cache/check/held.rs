use crate::storage::maintenance::legacy::association::{File, FixedFileStamp};

mod open;
mod reopen;

pub(super) struct Cache {
    pub(super) file: File,
    pub(super) stamp: FixedFileStamp,
}
