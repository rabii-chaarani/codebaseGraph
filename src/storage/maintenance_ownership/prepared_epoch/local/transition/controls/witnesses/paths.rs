use crate::storage::locks::{
    FixedControlError as Error, FixedControlKind as Kind, FixedControlProblem as Problem,
    FixedFileStamp,
};

use super::{CanonicalEpochFrame, LocalIo};

pub(super) fn verify(frame: &CanonicalEpochFrame<'_>, io: &mut LocalIo<'_>) -> Result<(), Error> {
    let expected = &frame.expected.record;
    for (path, kind, id) in [
        (frame.paths.root, Kind::Directory, expected.root),
        (frame.paths.root_use, Kind::File, expected.use_lock),
        (frame.paths.activity, Kind::File, expected.activity),
        (frame.paths.serial, Kind::File, expected.serial),
        (frame.paths.cohort, Kind::File, expected.cohort),
    ] {
        let file = io.open(path, kind, false)?;
        if FixedFileStamp::capture(&file, kind)?.identity() != id {
            return Err(Error::Invalid(Problem::Changed));
        }
    }
    Ok(())
}
