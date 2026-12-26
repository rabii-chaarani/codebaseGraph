use crate::storage::layout::managed::current::read_current;
use crate::storage::locks::{FixedFileStamp, RootedDirectory};
use crate::storage::maintenance::lifecycle::admission::PreparedTargetBinding;
use crate::storage::maintenance::lifecycle::generations::discovery::scan::failure::WalkError;

pub(super) fn verify(
    root: &RootedDirectory,
    before: FixedFileStamp,
    binding: &mut PreparedTargetBinding,
    cancel: &dyn Fn() -> bool,
) -> Result<(), WalkError> {
    if cancel() {
        return Err(WalkError::Cancelled);
    }
    if read_current(root).map_err(WalkError::Observation)?.2 != before
        || !binding.is_current().map_err(WalkError::Admission)?
    {
        return Err(WalkError::DispositionChanged);
    }
    Ok(())
}
