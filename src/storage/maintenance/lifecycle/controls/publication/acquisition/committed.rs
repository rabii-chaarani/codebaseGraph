use super::super::super::{CommitFact, PublisherBinding, SELECTOR_BYTES};
use super::super::read_exact_image;
use super::NativeError;
use crate::storage::locks::{FixedLockedFile, RootedDirectory};

mod decision;
mod slots;
mod stream;

pub(super) fn read(
    directory: &RootedDirectory,
    binding: &PublisherBinding,
    selector: &FixedLockedFile,
) -> Result<Option<CommitFact>, NativeError> {
    let Ok(bytes) = read_exact_image::<SELECTOR_BYTES>(selector.file()) else {
        return Ok(None);
    };
    let Some(slots) = slots::observe(directory, binding)? else {
        return Ok(None);
    };
    if !stream::same_name(directory, binding.stream)? {
        return Ok(None);
    }
    Ok(decision::committed(&bytes, &binding.incarnation, slots))
}
