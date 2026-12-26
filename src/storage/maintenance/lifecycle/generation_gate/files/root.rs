use std::path::Path;

use crate::error::NativeError;
use crate::storage::locks::{path_identity, RootedDirectory};

pub(in crate::storage::maintenance::lifecycle::generation_gate) fn open_readonly(
    path: &Path,
) -> Result<RootedDirectory, NativeError> {
    Ok(RootedDirectory::open_readonly_root(
        path,
        path_identity(path)?,
    )?)
}
