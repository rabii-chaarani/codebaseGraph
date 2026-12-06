use super::Headers;
use crate::storage::locks::FixedControlError;
use crate::storage::maintenance_legacy_bootstrap::raw_coordination;
use std::fs::File;

pub(super) fn read(gate: &File, owner: &File) -> Result<Headers, FixedControlError> {
    Ok(Headers {
        gate: raw_coordination(gate)?,
        owner: raw_coordination(owner)?,
    })
}
