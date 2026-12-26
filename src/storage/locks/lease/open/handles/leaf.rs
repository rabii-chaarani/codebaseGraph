mod metadata;

use super::{NativeError, OpenPolicy, Path};
use crate::storage::locks::{file_identity, file_link_count, path_identity};
use std::fs::{File, OpenOptions};

pub(in crate::storage::locks::lease::open) fn open_file(
    path: &Path,
    policy: OpenPolicy,
) -> Result<File, NativeError> {
    let create_file = matches!(policy, OpenPolicy::CreateParents | OpenPolicy::CreateFile);
    metadata::check_leaf(path, create_file)?;
    let file = OpenOptions::new()
        .create(create_file)
        .read(true)
        .write(!matches!(policy, OpenPolicy::ExistingReadOnly))
        .truncate(false)
        .open(path)?;
    if file_link_count(&file)? != 1 || file_identity(&file)? != path_identity(path)? {
        return Err(NativeError::InvalidInput(format!(
            "lock_identity_ambiguous: {}",
            path.display()
        )));
    }
    Ok(file)
}
