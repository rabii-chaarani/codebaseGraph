mod birth;

use super::{Capture, CleanupMemory, FixedControlError, MemoryBox, PreparedSourceObservationData};
use crate::storage::locks::FixedControlProblem as Problem;
use crate::storage::maintenance::legacy::guard::prepare_source_observation_with_owner_boxed;
use std::fs::File;

pub(super) fn read(
    capture: &Capture<'_>,
    owner: &File,
    memory: &CleanupMemory,
) -> Result<Option<MemoryBox<PreparedSourceObservationData>>, FixedControlError> {
    let pins = &capture.pins;
    match prepare_source_observation_with_owner_boxed(
        &capture.root,
        &pins.gate,
        &pins.state,
        capture.owner_name,
        owner,
        memory,
    ) {
        Ok(data) => Ok(Some(data)),
        Err(FixedControlError::Invalid(Problem::Busy)) => {
            birth::require_pending(&capture.root, &pins.state)?;
            Ok(None)
        }
        Err(_) => Ok(None),
    }
}
