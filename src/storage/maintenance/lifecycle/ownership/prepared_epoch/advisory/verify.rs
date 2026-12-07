use crate::storage::locks::{FixedControlError as Error, FixedControlScratch};
use crate::storage::maintenance::collection::budget::ReservedBytes;

use super::super::super::canonical_epoch::CanonicalEpochFrame;

mod epoch;
mod guards;
mod paths;

pub(super) fn current(
    frame: &CanonicalEpochFrame<'_>,
    read: &mut ReservedBytes,
    scratch: &mut FixedControlScratch,
) -> Result<bool, Error> {
    let Some(_guards) = guards::pin(frame, scratch)? else {
        return Ok(false);
    };
    if !paths::match_roots(frame, scratch)? {
        return Ok(false);
    }
    epoch::matches(frame, read, scratch)
}
