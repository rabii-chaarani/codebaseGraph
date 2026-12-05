use crate::error::NativeError;
use crate::storage::layout::root::FreshReferenceRoot;
use crate::storage::locks::{path_identity, LockMode, RootedDirectory, WriterLease};

use super::super::errors::invalid;

pub(super) fn open(
    fresh: &FreshReferenceRoot,
    writer: &WriterLease,
) -> Result<RootedDirectory, NativeError> {
    if !writer.verifies(writer.path(), LockMode::Exclusive)?
        || path_identity(fresh.path())? != fresh.identity()
    {
        return Err(invalid());
    }
    RootedDirectory::open(fresh.path(), fresh.identity()).map_err(Into::into)
}
