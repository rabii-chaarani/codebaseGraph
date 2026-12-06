use super::{invalid, FixedControlError, FixedFileStamp, RootedDirectory};
use crate::storage::layout::managed::current::read_current;

pub(in super::super::super) fn read_active(
    root: &RootedDirectory,
) -> Result<([u8; 128], u8, FixedFileStamp), FixedControlError> {
    read_current(root).map_err(|_| invalid())
}
