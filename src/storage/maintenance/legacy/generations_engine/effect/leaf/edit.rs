use crate::storage::locks::{FixedControlError, FixedFileStamp, RootedDirectory};
use crate::storage::maintenance::collection::budget::MutationGrant;
use std::fs::File;

mod cache;
mod payload;

pub(super) struct Removal<'a> {
    pub(super) stamp: Option<FixedFileStamp>,
    pub(super) cache_leaf: bool,
    pub(super) name: &'a [u8],
    pub(super) file: Option<&'a File>,
    pub(super) parent: &'a RootedDirectory,
    pub(super) cache: Option<&'a (RootedDirectory, RootedDirectory)>,
    pub(super) key: &'a [u8; 64],
}

pub(super) fn remove(
    removal: &Removal<'_>,
    grant: &mut MutationGrant,
) -> Result<(), FixedControlError> {
    payload::remove(removal, grant)?;
    if let Some((shard, directory)) = removal.cache {
        cache::discard_empty(shard, directory, removal.key, grant)?;
    }
    Ok(())
}
