mod birth;
pub(super) mod facts;
mod phase;
mod promotion;

use super::super::{
    intake::{admission::Permission, custody::Custody},
    PreparedLegacyStagingScope,
};
use crate::storage::locks::FixedControlError;
use crate::storage::maintenance::collection::budget::MutationGrant;
use facts::Accepted;

pub(super) fn prepare(
    prepared: &mut PreparedLegacyStagingScope,
    custody: &Custody,
    permission: &Permission,
    grant: &mut MutationGrant,
) -> Result<Accepted, FixedControlError> {
    let expected = facts::binding::current(prepared, custody)?;
    if custody.created {
        return birth::publish(prepared, custody, permission, expected, grant);
    }
    if prepared.observation.is_none() {
        return promotion::promote(prepared, custody, permission, grant);
    }
    let accepted = facts::read(prepared, custody, expected)?;
    phase::prepare(prepared, permission, custody, accepted, grant)
}
