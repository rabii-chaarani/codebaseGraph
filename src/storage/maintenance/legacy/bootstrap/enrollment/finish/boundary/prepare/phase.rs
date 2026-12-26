mod action;
mod publication;
mod record;

use super::{files::Payload, Boundary, Permission, PreparedLegacyScope};
use crate::storage::locks::FixedControlError;
use crate::storage::maintenance::collection::budget::MutationGrant;

pub(super) fn prepare(
    prepared: &mut PreparedLegacyScope,
    boundary: &mut Boundary,
    payload: Payload,
    permission: &Permission<'_>,
    grant: &mut MutationGrant,
) -> Result<(), FixedControlError> {
    let accepted = &mut boundary.accepted;
    if action::needs_publication(accepted.record.phase, permission.cohort.is_some())? {
        record::update(
            prepared,
            &boundary.custody,
            &boundary.guards.root_use,
            accepted,
            payload,
            permission,
        )?;
        return publication::publish(prepared, &boundary.custody.state.file, accepted, grant);
    }
    Ok(())
}
