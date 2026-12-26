use super::{invalid, FixedControlError, FixedFileStamp, Job};

pub(super) fn verify(
    job: &Job,
    index: u16,
    stamp: FixedFileStamp,
) -> Result<(), FixedControlError> {
    let version = job.owner.as_ref().unwrap().closed_version();
    let expected = if index == 0 {
        version.database_stamp()
    } else {
        version.manifest_stamp()
    };
    if expected != Some(stamp) {
        return Err(invalid());
    }
    Ok(())
}
