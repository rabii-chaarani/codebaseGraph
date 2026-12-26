use super::Request;
use crate::storage::locks::FixedControlError;
use crate::storage::maintenance::collection::budget::MemoryBox;
use crate::storage::maintenance::legacy::engine::{staging_metadata, staging_origin};
use crate::storage::maintenance::legacy::generations_engine::invalid;
use crate::storage::maintenance::lifecycle::admission::PreparedPrivateMetadata;

pub(super) fn prepare(
    request: &Request<'_>,
) -> Result<MemoryBox<PreparedPrivateMetadata>, FixedControlError> {
    if (request.cancel)() {
        return Err(invalid());
    }
    let origin = staging_origin(
        request.target,
        request.domain,
        request.expected,
        request.memory,
    )?;
    staging_metadata(request.target, &origin, request.memory)
}
