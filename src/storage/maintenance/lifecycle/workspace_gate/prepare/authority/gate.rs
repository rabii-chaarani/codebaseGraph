use std::fs::File;
use std::path::Path;

use crate::storage::locks::{
    self, FixedControlError, FixedControlKind, FixedControlScratch, FixedFileStamp,
};

use super::super::super::errors::{fixed_invalid, fixed_native};

pub(super) fn observe(
    gate: &Path,
    incarnation: [u8; 32],
    scratch: &mut FixedControlScratch,
) -> Result<(File, FixedFileStamp), FixedControlError> {
    let file = locks::open_fixed_control(gate, FixedControlKind::File, false, scratch)?;
    let stamp = FixedFileStamp::capture(&file, FixedControlKind::File)?;
    if locks::read_coordination_incarnation(&file).map_err(fixed_native)? != Some(incarnation) {
        return Err(fixed_invalid());
    }
    Ok((file, stamp))
}
