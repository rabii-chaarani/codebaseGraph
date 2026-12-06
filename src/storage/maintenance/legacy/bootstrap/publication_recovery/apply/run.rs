use super::{held, reopened, Scope};
use crate::storage::locks::{FixedControlError, FixedControlScratch};
use crate::storage::maintenance::collection::budget::MutationGrant;
use crate::storage::maintenance::legacy::bootstrap::LegacySourceOwner;
use crate::storage::maintenance::legacy::guard::PreparedSourceRecovery;

#[inline(never)]
pub(in crate::storage::maintenance::legacy::bootstrap::publication_recovery) fn recover(
    scope: Scope<'_>,
    plan: &PreparedSourceRecovery,
    owner: Option<&mut LegacySourceOwner>,
    scratch: &mut FixedControlScratch,
    grant: &mut MutationGrant,
) -> Result<bool, FixedControlError> {
    let state = scope.open(scratch, grant)?;
    match owner {
        Some(owner) => held::apply(plan, &state, owner, grant)?,
        None => reopened::apply(plan, &state, scratch, grant)?,
    }
    Ok(true)
}
