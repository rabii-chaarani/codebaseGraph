mod absence;
mod owner;

use super::super::{LegacySourceOwner, PreparedLegacyScope};
use super::with_legacy_root_completion;
use crate::storage::locks::{FixedControlError, FixedControlProblem as Problem};
use crate::storage::maintenance::{
    collection::budget::{CleanupMemory, MutationGrant},
    legacy::guard::invalid,
};

/// Records completion after the source names have been removed under custody.
pub(crate) fn finish_legacy_retirement(
    prepared: &mut PreparedLegacyScope,
    owner: &mut LegacySourceOwner,
    grant: &mut MutationGrant,
    memory: &CleanupMemory,
) -> Result<(), FixedControlError> {
    let next = owner::removed(owner.record)?;
    let publication = prepared
        .publication
        .take()
        .ok_or_else(|| invalid(Problem::InvalidRecord))?;
    let result =
        with_legacy_root_completion(prepared, owner, grant, memory, &mut |authority, grant| {
            let state = absence::open_state(authority, &owner.binding)?;
            publication.publish(&state, owner.binding, owner.commit, next, grant)
        });
    prepared.publication = Some(publication);
    super::super::retain::publication(owner, result?, next)
}
