mod binding;
mod read;

use super::COHORT_FILE;
use {
    crate::storage::locks::FixedControlError, crate::storage::locks::FixedControlKind,
    crate::storage::locks::FixedFileStamp, crate::storage::locks::RootedDirectory,
    crate::storage::maintenance::lifecycle::ownership::ReferenceEpochRecord,
};

pub(super) fn capture(
    root: &RootedDirectory,
    epoch: &ReferenceEpochRecord,
) -> Result<Option<FixedFileStamp>, FixedControlError> {
    let cohort_file = root.open_readonly_file(COHORT_FILE)?;
    let stamp = FixedFileStamp::capture(&cohort_file, FixedControlKind::File)?;
    let cohort = read::read_record(&cohort_file, &stamp)?;
    if !binding::matches_epoch(&cohort, &stamp, epoch) {
        return Ok(None);
    }
    stamp.recheck(&cohort_file)?;
    Ok(Some(stamp))
}
