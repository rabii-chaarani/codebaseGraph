use crate::storage::maintenance::collection::backup::{
    admission, FixedControlError, MemoryBox, PreparedPrivateMetadata,
};

use super::Request;

#[inline(never)]
pub(super) fn boxed(
    request: &Request<'_>,
    scope: &admission::RootOriginBinding,
    required: bool,
) -> Result<Option<MemoryBox<PreparedPrivateMetadata>>, FixedControlError> {
    let metadata = match admission::prepare_private_metadata(request.target, scope, request.memory)
    {
        Ok(metadata) => metadata,
        Err(_) if !required => return Ok(None),
        Err(error) => return Err(error),
    };
    MemoryBox::new(metadata, request.memory)
        .map(Some)
        .map_err(FixedControlError::Resource)
}
