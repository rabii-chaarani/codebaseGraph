use crate::storage::maintenance::collection::backup::{File, FixedFileStamp, RootedDirectory};

pub(super) struct Source<'a> {
    pub(super) source: &'a RootedDirectory,
    pub(super) receipt: Option<&'a File>,
    pub(super) scratch: &'a mut [u8; 4096],
    pub(super) restored: FixedFileStamp,
}
