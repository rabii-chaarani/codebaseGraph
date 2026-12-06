mod facts;
mod headers;

use super::super::{capture::Capture, Headers};
use crate::storage::locks::FixedControlError;
use crate::storage::maintenance::legacy::guard::PreparedSourceObservationData;
use std::fs::File;
use {
    crate::storage::maintenance::collection::budget::CleanupMemory,
    crate::storage::maintenance::collection::budget::MemoryBox,
};

pub(super) fn read(
    capture: &Capture<'_>,
    held_owner: Option<&File>,
    memory: &CleanupMemory,
) -> Result<Option<(PreparedSourceObservationData, Headers)>, FixedControlError> {
    let reopened;
    let owner = if let Some(owner) = held_owner {
        owner
    } else {
        reopened = capture.root.open_readonly_file(capture.owner_name)?;
        &reopened
    };
    let Some(data) = facts::read(capture, owner, memory)?.map(MemoryBox::into_inner) else {
        return Ok(None);
    };
    let headers = headers::read(&capture.pins.gate, owner)?;
    Ok(Some((data, headers)))
}
