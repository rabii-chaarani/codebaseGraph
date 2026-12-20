use crate::storage::locks::{
    open_fixed_control, FixedControlError, FixedControlKind, FixedControlScratch,
};
use std::fs::File;
use std::path::Path;

pub(super) fn open(
    path: &Path,
    kind: FixedControlKind,
    scratch: &mut FixedControlScratch,
) -> Result<Option<File>, FixedControlError> {
    crate::storage::maintenance::legacy::optional_control(open_fixed_control(
        path, kind, false, scratch,
    ))
}
