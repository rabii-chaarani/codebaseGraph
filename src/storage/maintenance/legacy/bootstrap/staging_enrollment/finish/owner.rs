mod authority;
mod enrolled;
use crate::storage::maintenance::legacy::bootstrap::pins;
mod source;

use super::super::{intake::custody::Custody, LegacySourceOwner, PreparedLegacyStagingScope};
use super::settle::facts::Accepted;
use crate::storage::locks::FixedControlError;
pub(in crate::storage::maintenance::legacy::bootstrap::staging_enrollment) use enrolled::Enrolled;

pub(super) fn capture(
    prepared: &PreparedLegacyStagingScope,
    custody: Custody,
    accepted: Accepted,
) -> Result<Enrolled, FixedControlError> {
    let pins = pins::capture(
        &custody.state,
        custody.gate.file(),
        custody.owner.file(),
        &custody.roots.root,
    )?;
    let owner = source::retain(prepared, custody.owner, custody.floor, accepted, pins);
    Ok(Enrolled {
        owner,
        _state: custody.state,
        gate: custody.gate,
        roots: custody.roots,
    })
}
