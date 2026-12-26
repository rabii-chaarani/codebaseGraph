use crate::storage::locks::{
    FixedControlError as Error, FixedControlKind as Kind, FixedControlScratch, FixedFileStamp,
    FixedLockedFile, LockMode,
};

use super::CanonicalEpochFrame;

mod open;

pub(super) struct ObservedGuards {
    _activity: FixedLockedFile,
    _root_use: FixedLockedFile,
}

pub(super) fn pin(
    frame: &CanonicalEpochFrame<'_>,
    scratch: &mut FixedControlScratch,
) -> Result<Option<ObservedGuards>, Error> {
    let Some(root_use) = open::pin(frame.paths.root_use, false, LockMode::Shared, scratch)? else {
        return Ok(None);
    };
    let Some(activity) = open::pin(frame.paths.activity, true, LockMode::Exclusive, scratch)?
    else {
        return Ok(None);
    };
    let expected = &frame.expected.record;
    if FixedFileStamp::capture(root_use.file(), Kind::File)?.identity() != expected.use_lock
        || !root_use.matches_fixed_header(&frame.coordination_header)?
        || FixedFileStamp::capture(activity.file(), Kind::File)?.identity() != expected.activity
    {
        return Ok(None);
    }
    Ok(Some(ObservedGuards {
        _activity: activity,
        _root_use: root_use,
    }))
}
