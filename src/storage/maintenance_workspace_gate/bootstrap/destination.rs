use std::path::Path;

use crate::error::NativeError;
use crate::storage::locks::{path_identity, FileIdentity, LockMode, RootedDirectory, WriterLease};

use super::super::errors::invalid;

pub(super) fn open(
    path: &Path,
    identity: FileIdentity,
    writer: &WriterLease,
) -> Result<RootedDirectory, NativeError> {
    if !writer.verifies(writer.path(), LockMode::Exclusive)? || path_identity(path)? != identity {
        return Err(invalid());
    }
    RootedDirectory::open(path, identity).map_err(Into::into)
}
