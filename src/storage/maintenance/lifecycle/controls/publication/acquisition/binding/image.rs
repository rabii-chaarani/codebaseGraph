use super::super::super::read_exact_image;
use super::{Image, NativeError, PublisherBinding, RootedDirectory};
use crate::storage::maintenance::lifecycle::controls::BINDING_NAME;

pub(super) fn read(directory: &RootedDirectory) -> Result<Option<Image>, NativeError> {
    let file = match directory.open_readonly_file(BINDING_NAME) {
        Ok(file) => file,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(error.into()),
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
