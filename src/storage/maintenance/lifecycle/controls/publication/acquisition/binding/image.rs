use super::super::super::read_exact_image;
use super::{Image, NativeError, PublisherBinding, RootedDirectory};
use crate::storage::maintenance::lifecycle::controls::BINDING_NAME;

pub(super) fn read(directory: &RootedDirectory) -> Result<Option<Image>, NativeError> {
    let Some(file) =
        crate::storage::maintenance::missing_as_none(directory.open_readonly_file(BINDING_NAME))?
    else {
        return Ok(None);
    };
    let Ok(bytes) = read_exact_image(&file) else {
        return Ok(None);
    };
    let Ok(binding) = PublisherBinding::decode(&bytes) else {
        return Ok(None);
    };
    Ok(Some(Image {
        file,
        record: binding,
        bytes,
    }))
}
