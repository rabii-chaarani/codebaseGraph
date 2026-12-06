mod files;
mod phase;
mod proof;

use super::Boundary;
use crate::storage::locks::FixedControlError;
use crate::storage::maintenance::collection::budget::MutationGrant;
use {
    crate::storage::maintenance::legacy::bootstrap::enrollment::permission::Permission,
    crate::storage::maintenance::legacy::bootstrap::PreparedLegacyScope,
};

pub(super) fn prepare(
    prepared: &mut PreparedLegacyScope,
    boundary: &mut Boundary,
    permission: &Permission<'_>,
    grant: &mut MutationGrant,
) -> Result<(), FixedControlError> {
    let payload = files::read(prepared, boundary.accepted.record.phase, grant)?;
    proof::verify(
        prepared,
        &boundary.accepted.record,
        permission.confirmation.as_ref(),
        grant,
    )?;
    phase::prepare(prepared, boundary, payload, permission, grant)
}
