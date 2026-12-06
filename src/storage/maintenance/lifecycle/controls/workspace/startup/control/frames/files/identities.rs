use super::{invalid_control_io, File, NativeError, PublisherBinding};
use crate::storage::locks::file_identity;

pub(super) fn verify(
    binding: &PublisherBinding,
    selector: &File,
    data0: &File,
    data1: &File,
) -> Result<(), NativeError> {
    if file_identity(selector)? != binding.selector
        || file_identity(data0)? != binding.data[0]
        || file_identity(data1)? != binding.data[1]
    {
        return Err(invalid_control_io().into());
    }
    Ok(())
}
