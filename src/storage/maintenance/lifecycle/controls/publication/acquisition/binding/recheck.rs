use super::super::super::read_exact_image;
use super::{BoundRoot, NativeError, BINDING_BYTES};
use crate::storage::locks::file_identity;
use crate::storage::maintenance::lifecycle::controls::BINDING_NAME;

pub(in super::super) fn same_name(bound: &BoundRoot) -> Result<bool, NativeError> {
    let named = bound.directory.open_readonly_file(BINDING_NAME)?;
    Ok(file_identity(&named)? == file_identity(&bound.image.file)?
        && read_exact_image::<BINDING_BYTES>(&named).ok().as_ref() == Some(&bound.image.bytes))
}
