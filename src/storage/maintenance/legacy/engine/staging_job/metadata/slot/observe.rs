mod header;

use super::super::super::super::dispatch::Request;
use super::super::super::super::FixedControlError;
use super::super::{staging_metadata, staging_origin};
use super::{BoundSlot, ObservedSlot};

pub(in crate::storage::maintenance::legacy::engine) fn observe_slot(
    request: &Request<'_>,
) -> Result<ObservedSlot, FixedControlError> {
    let scope = staging_origin(
        request.target,
        request.domain,
        request.expected,
        request.memory,
    )?;
    let metadata = staging_metadata(request.target, &scope, request.memory)?;
    let header = header::boxed_staging_header(&metadata, request.memory)?;
    Ok(ObservedSlot {
        bound: BoundSlot { scope, metadata },
        header,
    })
}
