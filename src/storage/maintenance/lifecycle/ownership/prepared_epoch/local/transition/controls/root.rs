use crate::storage::locks::{
    FixedControlError as Error, FixedControlKind as Kind, FixedControlProblem as Problem,
    FixedFileStamp, FixedLockedFile, LockMode,
};

use super::{activity, CanonicalEpochFrame, LocalIo};

pub(super) fn pin(
    frame: &CanonicalEpochFrame<'_>,
    borrowed: Option<&FixedLockedFile>,
    io: &mut LocalIo<'_>,
) -> Result<Option<FixedLockedFile>, Error> {
    let owned = if borrowed.is_none() {
        Some(activity::lock(
            frame.paths.root_use,
            LockMode::Shared,
            false,
            io,
        )?)
    } else {
        None
    };
    let held = borrowed
        .or(owned.as_ref())
        .ok_or(Error::Invalid(Problem::Busy))?;
    if borrowed.is_some() && held.mode() != LockMode::Exclusive {
        return Err(Error::Invalid(Problem::Busy));
    }
    if FixedFileStamp::capture(held.file(), Kind::File)?.identity()
        != frame.expected.record.use_lock
        || !held.matches_fixed_header(&frame.coordination_header)?
    {
        return Err(Error::Invalid(Problem::Changed));
    }
    Ok(owned)
}
