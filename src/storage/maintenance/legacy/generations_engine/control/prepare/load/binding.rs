use super::{invalid, Control, FixedControlError, Job};
use crate::storage::maintenance::legacy::bootstrap::LegacyClosedVersion;

pub(super) fn verify(
    control: &Control,
    job: &Job,
    version: LegacyClosedVersion,
) -> Result<(), FixedControlError> {
    if control.mode != job.mode
        || !version.same_job_source(&control.source)
        || control.member != job.member_name
        || control.member_len != job.member_len
    {
        return Err(invalid());
    }
    Ok(())
}
