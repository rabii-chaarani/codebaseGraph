use crate::storage::locks::FixedControlError;
use crate::storage::maintenance_budget::{GrantExhausted, MutationGrant};

pub(super) fn require_capacity(grant: &MutationGrant) -> Result<(), FixedControlError> {
    grant.check()?;
    if grant.remaining_entries() < 48 {
        return Err(FixedControlError::Grant(GrantExhausted::Entries));
    }
    Ok(())
}
