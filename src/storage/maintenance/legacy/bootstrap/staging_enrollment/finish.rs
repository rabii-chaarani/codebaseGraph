mod owner;
mod settle;

use super::{intake::Ready, PreparedLegacyStagingScope};
use crate::storage::locks::FixedControlError;
use crate::storage::maintenance::collection::budget::MutationGrant;
use owner::Enrolled;

pub(super) fn prepare(
    prepared: &mut PreparedLegacyStagingScope,
    ready: Ready,
    grant: &mut MutationGrant,
) -> Result<Enrolled, FixedControlError> {
    let accepted = settle::prepare(prepared, &ready.custody, &ready.permission, grant)?;
    owner::capture(prepared, ready.custody, accepted)
}
