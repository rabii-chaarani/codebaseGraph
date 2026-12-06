use crate::storage::maintenance::legacy::association::{
    BackupCache, FixedFileStamp, RootedDirectory,
};

mod open;
mod read;

pub(in crate::storage::maintenance::legacy::association) use open::open_cache;

/// Key comparators may nest two logical sources while native DB and manifest
/// remain pinned. Each positional read borrows one payload descriptor and drops
/// it before the other source reads, preserving the aggregate three-FD bound.
pub(in crate::storage::maintenance::legacy::association) struct CacheKeySource<'a> {
    pub(in crate::storage::maintenance::legacy::association) root: &'a RootedDirectory,
    pub(in crate::storage::maintenance::legacy::association) key: [u8; 32],
    pub(in crate::storage::maintenance::legacy::association) backup: Option<BackupCache>,
    pub(in crate::storage::maintenance::legacy::association) stamp: FixedFileStamp,
}
