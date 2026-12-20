mod record;

use super::{Accepted, Custody, Permission, PreparedLegacyStagingScope};
use crate::storage::locks;
use crate::storage::maintenance::{
    collection::budget::MutationGrant,
    legacy::guard::{invalid, Binding},
};

pub(super) fn publish(
    prepared: &mut PreparedLegacyStagingScope,
    custody: &Custody,
    permission: &Permission,
    binding: Binding,
    grant: &mut MutationGrant,
) -> Result<Accepted, locks::FixedControlError> {
    if !permission.permits_creation() {
        return Err(invalid(locks::FixedControlProblem::InvalidRecord));
    }
    let record = record::initial(prepared, custody, permission, binding.gate);
    let birth = prepared
        .birth
        .as_mut()
        .ok_or_else(|| invalid(locks::FixedControlProblem::InvalidRecord))?;
    if let Some(generation) = permission.confirmation {
        if birth.capsule.mode != 1 || birth.capsule.permission.operator_generation != generation {
            return Err(invalid(locks::FixedControlProblem::Changed));
        }
    } else if permission.cohort.is_none() || birth.capsule.mode != 2 {
        return Err(invalid(locks::FixedControlProblem::InvalidRecord));
    }
    birth.publish_created(&custody.roots.root, &custody.state, binding, record, grant)?;
    Err(invalid(locks::FixedControlProblem::Busy))
}
