use crate::storage::locks::FixedControlError;
use {
    crate::storage::maintenance::collection::budget::GrantExhausted,
    crate::storage::maintenance::collection::budget::MutationGrant,
};

pub(super) fn require_capacity(grant: &MutationGrant) -> Result<(), FixedControlError> {
    grant.check()?;
    if grant.remaining_entries() < 48 {
        return Err(FixedControlError::Grant(GrantExhausted::Entries));
    }
    Ok(())
}
