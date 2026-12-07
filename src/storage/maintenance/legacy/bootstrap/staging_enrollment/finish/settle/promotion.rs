use super::{Accepted, Custody, Permission, PreparedLegacyStagingScope};
use crate::storage::locks::{FixedControlError, FixedControlProblem as Problem};
use crate::storage::maintenance::collection::budget::MutationGrant;
use crate::storage::maintenance::legacy::guard::invalid;

pub(super) fn promote(
    prepared: &mut PreparedLegacyStagingScope,
    custody: &Custody,
    permission: &Permission,
    grant: &mut MutationGrant,
) -> Result<Accepted, FixedControlError> {
    let birth = prepared
        .birth
        .as_mut()
        .ok_or_else(|| invalid(Problem::InvalidRecord))?;
    if birth.capsule.mode == 1 {
        if birth.capsule.permission.confirmation != prepared.binding.digest() {
            return Err(invalid(Problem::Changed));
        }
    } else if birth.capsule.mode != 2 || permission.cohort.is_none() {
        return Err(invalid(Problem::InvalidRecord));
    }
    birth.promote(
        &custody.roots.root,
        &custody.state,
        custody.gate.file(),
        custody.owner.file(),
        grant,
    )?;
    Err(invalid(Problem::Busy))
}
