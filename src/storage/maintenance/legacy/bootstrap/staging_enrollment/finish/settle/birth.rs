mod record;

use super::{Accepted, Custody, Permission, PreparedLegacyStagingScope};
use crate::storage::locks::{FixedControlError, FixedControlProblem as Problem};
use crate::storage::maintenance::collection::budget::MutationGrant;
use {
    crate::storage::maintenance::legacy::guard::invalid,
    crate::storage::maintenance::legacy::guard::Binding,
};

pub(super) fn publish(
    prepared: &mut PreparedLegacyStagingScope,
    custody: &Custody,
    permission: &Permission,
    binding: Binding,
    grant: &mut MutationGrant,
) -> Result<Accepted, FixedControlError> {
    if !permission.permits_creation() {
        return Err(invalid(Problem::InvalidRecord));
    }
    let record = record::initial(prepared, custody, permission, binding.gate);
    let birth = prepared
        .birth
        .as_mut()
        .ok_or_else(|| invalid(Problem::InvalidRecord))?;
    if let Some(generation) = permission.confirmation {
        if birth.capsule.mode != 1 || birth.capsule.permission.operator_generation != generation {
            return Err(invalid(Problem::Changed));
        }
    } else if permission.cohort.is_none() || birth.capsule.mode != 2 {
        return Err(invalid(Problem::InvalidRecord));
    }
    birth.publish_created(&custody.roots.root, &custody.state, binding, record, grant)?;
    Err(invalid(Problem::Busy))
}
