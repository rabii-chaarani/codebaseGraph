use super::{read_exact_image, NativeError, PublisherBinding, RootedDirectory};
use crate::storage::locks::file_identity;
use {
    crate::storage::maintenance::lifecycle::controls::decode_slot,
    crate::storage::maintenance::lifecycle::controls::SlotFact,
    crate::storage::maintenance::lifecycle::controls::DATA_NAMES,
    crate::storage::maintenance::lifecycle::controls::SLOT_BYTES,
};

pub(super) fn observe(
    directory: &RootedDirectory,
    binding: &PublisherBinding,
) -> Result<Option<[Option<SlotFact>; 2]>, NativeError> {
    let mut slots = [None; 2];
    for (index, slot) in slots.iter_mut().enumerate() {
        let file = directory.open_readonly_file(DATA_NAMES[index])?;
        if file_identity(&file)? != binding.data[index] {
            return Ok(None);
        }
        let Ok(image) = read_exact_image::<SLOT_BYTES>(&file) else {
            return Ok(None);
        };
        *slot = decode_slot(&image, &binding.incarnation).ok();
    }
    Ok(Some(slots))
}
