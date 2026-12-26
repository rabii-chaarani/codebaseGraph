use crate::storage::locks::{
    FixedControlError as Error, FixedControlKind as Kind, FixedControlProblem as Problem,
    FixedFileStamp, FixedLockedFile,
};

use super::{CanonicalEpochFrame, LocalIo};

mod paths;

pub(super) fn verify(
    frame: &CanonicalEpochFrame<'_>,
    activity: &FixedLockedFile,
    serial: &FixedLockedFile,
    io: &mut LocalIo<'_>,
) -> Result<(), Error> {
    paths::verify(frame, io)?;
    let expected = &frame.expected.record;
    if FixedFileStamp::capture(activity.file(), Kind::File)?.identity() != expected.activity
        || FixedFileStamp::capture(serial.file(), Kind::File)?.identity() != expected.serial
    {
        return Err(Error::Invalid(Problem::Changed));
    }
    Ok(())
}
