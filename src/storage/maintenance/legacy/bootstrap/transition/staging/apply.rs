mod effect;

use super::super::{record, retain, take};
use crate::storage::locks::FixedControlError;
use crate::storage::maintenance::legacy::guard::LegacyPhase;
use {
    crate::storage::maintenance::collection::budget::CleanupMemory,
    crate::storage::maintenance::collection::budget::MutationGrant,
};
use {
    crate::storage::maintenance::legacy::bootstrap::LegacySourceOwner,
    crate::storage::maintenance::legacy::bootstrap::PreparedLegacyStagingScope,
};

pub(super) fn advance(
    prepared: &mut PreparedLegacyStagingScope,
    owner: &mut LegacySourceOwner,
    next: LegacyPhase,
    grant: &mut MutationGrant,
    memory: &CleanupMemory,
) -> Result<(), FixedControlError> {
    let updated = record::next(owner.record, next)?;
    let publication = take::prepared(&mut prepared.publication)?;
    let result = effect::publish(prepared, owner, &publication, updated, grant, memory);
    prepared.publication = Some(publication);
    retain::publication(owner, result?, updated)
}
