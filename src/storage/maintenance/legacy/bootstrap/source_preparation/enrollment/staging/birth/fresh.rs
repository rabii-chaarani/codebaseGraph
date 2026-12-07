mod binding;
mod record;

use super::{PreparedLegacyStagingScope, Request};
use crate::storage::locks::FileIdentity;
use crate::storage::maintenance::legacy::guard::SourceCreationCapsule;

pub(super) fn create(
    prepared: &PreparedLegacyStagingScope,
    root: FileIdentity,
    request: Request,
) -> SourceCreationCapsule {
    SourceCreationCapsule {
        mode: request.mode,
        template: binding::template(prepared, root),
        permission: record::permission(prepared, request.generation),
    }
}
