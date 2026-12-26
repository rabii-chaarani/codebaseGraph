use crate::storage::locks::{FixedControlError, FixedControlKind, FixedFileStamp};
use crate::storage::maintenance::legacy::generations_engine::plan::Preparation;
use crate::storage::maintenance::legacy::generations_engine::{
    control::Control, hash, recognize_leaf, Job, UNLINK,
};
use std::fs::File;

pub(super) fn observe(
    preparation: &Preparation<'_>,
    job: &Job,
    control: &mut Control,
    file: Option<&mut File>,
) -> Result<(), FixedControlError> {
    if let Some(file) = file {
        let stamp = FixedFileStamp::capture(file, FixedControlKind::File)?;
        recognize_leaf(job, control.index, file, stamp, preparation.memory)?;
        control.digest = hash(file, stamp, preparation.memory, preparation.cancel)?;
        control.stamp = Some(stamp);
        control.stage = UNLINK;
    } else {
        control.index += 1;
    }
    Ok(())
}
