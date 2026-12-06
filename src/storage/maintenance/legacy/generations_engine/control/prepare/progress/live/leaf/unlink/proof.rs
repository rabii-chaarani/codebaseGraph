use crate::storage::locks::FixedControlError;
use crate::storage::maintenance::legacy::generations_engine::plan::Preparation;
use crate::storage::maintenance::legacy::generations_engine::{control::Control, hash, invalid};
use std::fs::File;

pub(in super::super::super) fn recheck(
    preparation: &Preparation<'_>,
    control: &Control,
    file: Option<&mut File>,
) -> Result<(), FixedControlError> {
    if let Some(file) = file {
        let stamp = control.stamp.ok_or_else(invalid)?;
        stamp.recheck(file)?;
        if hash(file, stamp, preparation.memory, preparation.cancel)? != control.digest {
            return Err(invalid());
        }
    }
    Ok(())
}
