use crate::storage::maintenance::collection::backup::{
    FixedControlError, MemoryBox, PreparedCanonical, PreparedPrivateMetadata,
};

use super::Request;
use crate::storage::maintenance::lifecycle::controls::RecoveryStep;

mod canonical;
mod metadata;

pub(in crate::storage::maintenance::collection::backup) struct Handles {
    pub(in crate::storage::maintenance::collection::backup) canonical: MemoryBox<PreparedCanonical>,
    pub(in crate::storage::maintenance::collection::backup) metadata:
        MemoryBox<PreparedPrivateMetadata>,
}

#[inline(never)]
pub(super) fn acquire(
    request: &Request<'_>,
    required: bool,
) -> Result<Option<Handles>, FixedControlError> {
    let Some(canonical) = canonical::boxed(request, required)? else {
        return Ok(None);
    };
    let Some(metadata) = metadata::boxed(request, &canonical.origin_scope(), required)? else {
        return Ok(None);
    };
    if !matches!(metadata.recovery(), RecoveryStep::Committed(_)) {
        return Ok(None);
    }
    Ok(Some(Handles {
        canonical,
        metadata,
    }))
}
