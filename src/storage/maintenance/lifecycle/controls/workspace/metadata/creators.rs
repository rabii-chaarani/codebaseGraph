use crate::error::NativeError;
use crate::storage::locks::{FileIdentity, RootedDirectory};
use std::path::Path;
use {
    crate::storage::maintenance::lifecycle::controls::invalid_control_io,
    crate::storage::maintenance::lifecycle::controls::WorkspaceMetadataCreator,
    crate::storage::maintenance::lifecycle::controls::ROOT_METADATA_NAMES,
};

mod member;

pub(in super::super::super) fn validate_metadata_creators(
    root: &Path,
    id: FileIdentity,
    creators: &[Option<WorkspaceMetadataCreator>; 3],
) -> Result<(), NativeError> {
    let directory = RootedDirectory::open_readonly_root(root, id)?;
    for (name, creator) in ROOT_METADATA_NAMES.into_iter().zip(creators) {
        match (directory.open_readonly_file(name), creator) {
            (Ok(file), Some(creator)) => member::verify(&file, creator)?,
            (Err(error), None) if error.kind() == std::io::ErrorKind::NotFound => {}
            (Err(error), _) => return Err(error.into()),
            _ => return Err(invalid_control_io().into()),
        }
    }
    Ok(())
}
