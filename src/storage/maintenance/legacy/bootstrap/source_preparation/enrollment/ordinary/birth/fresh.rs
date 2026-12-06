mod binding;
mod record;

use super::{PreparedLegacyScope, Request};
use crate::storage::locks::{FileIdentity, FixedControlError};
use crate::storage::maintenance::legacy::guard::SourceCreationCapsule;

pub(super) fn create(
    prepared: &PreparedLegacyScope,
    root: FileIdentity,
    request: &Request,
) -> Result<SourceCreationCapsule, FixedControlError> {
    Ok(SourceCreationCapsule {
        mode: request.mode,
        template: binding::template(prepared, root),
        permission: record::permission(prepared, request)?,
    })
}
