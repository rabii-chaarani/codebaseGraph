use super::{invalid_control_io, read_exact_image, NativeError, PublisherBinding, RootedDirectory};
use std::fs::File;
use {
    crate::storage::maintenance::lifecycle::controls::DATA_NAMES,
    crate::storage::maintenance::lifecycle::controls::SELECTOR_BYTES,
    crate::storage::maintenance::lifecycle::controls::SELECTOR_NAME,
};

mod identities;

pub(super) struct Images {
    pub(super) data1: File,
    pub(super) data0: File,
    _selector_file: File,
    pub(super) selector: [u8; SELECTOR_BYTES],
}

pub(super) fn open(
    directory: &RootedDirectory,
    binding: &PublisherBinding,
) -> Result<Images, NativeError> {
    let selector_file = directory.open_readonly_file(SELECTOR_NAME)?;
    let selector = read_exact_image::<SELECTOR_BYTES>(&selector_file)?;
    let data0 = directory.open_readonly_file(DATA_NAMES[0])?;
    let data1 = directory.open_readonly_file(DATA_NAMES[1])?;
    identities::verify(binding, &selector_file, &data0, &data1)?;
    Ok(Images {
        data1,
        data0,
        _selector_file: selector_file,
        selector,
    })
}
