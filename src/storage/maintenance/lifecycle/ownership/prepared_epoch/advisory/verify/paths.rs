use std::path::Path;

use crate::storage::locks::{
    open_fixed_control, FileIdentity, FixedControlError as Error, FixedControlKind as Kind,
    FixedControlScratch, FixedFileStamp,
};

use super::CanonicalEpochFrame;

mod references;

pub(super) fn match_roots(
    frame: &CanonicalEpochFrame<'_>,
    scratch: &mut FixedControlScratch,
) -> Result<bool, Error> {
    let expected = &frame.expected.record;
    for (path, kind, id) in [
        (frame.paths.root, Kind::Directory, expected.root),
        (
            frame.paths.destination,
            Kind::Directory,
            expected.scope.destination,
        ),
        (frame.paths.writer, Kind::File, expected.scope.writer),
        (frame.paths.root_use, Kind::File, expected.use_lock),
        (frame.paths.activity, Kind::File, expected.activity),
    ] {
        if !identity_matches(path, kind, id, scratch)? {
            return Ok(false);
        }
    }
    references::match_roots(frame, scratch)
}

fn identity_matches(
    path: &Path,
    kind: Kind,
    identity: FileIdentity,
    scratch: &mut FixedControlScratch,
) -> Result<bool, Error> {
    let file = open_fixed_control(path, kind, false, scratch)?;
    Ok(FixedFileStamp::capture(&file, kind)?.identity() == identity)
}
