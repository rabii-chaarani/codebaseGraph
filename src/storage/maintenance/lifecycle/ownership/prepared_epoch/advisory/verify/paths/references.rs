use crate::storage::locks::{
    FixedControlError as Error, FixedControlKind as Kind, FixedControlScratch,
};

use super::{identity_matches, CanonicalEpochFrame};

pub(super) fn match_roots(
    frame: &CanonicalEpochFrame<'_>,
    scratch: &mut FixedControlScratch,
) -> Result<bool, Error> {
    for (path, id) in frame
        .paths
        .reference_roots
        .into_iter()
        .zip(frame.expected.record.scope.reference_roots)
    {
        match (path, id) {
            (Some(path), Some(id)) => {
                if !identity_matches(path, Kind::Directory, id, scratch)? {
                    return Ok(false);
                }
            }
            (None, None) => (),
            _ => return Ok(false),
        }
    }
    Ok(true)
}
