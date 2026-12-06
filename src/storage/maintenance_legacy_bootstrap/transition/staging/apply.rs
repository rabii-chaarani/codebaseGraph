mod effect;

use super::super::{record, retain, take};
use crate::storage::locks::FixedControlError;
use crate::storage::maintenance_budget::{CleanupMemory, MutationGrant};
use crate::storage::maintenance_legacy_bootstrap::{LegacySourceOwner, PreparedLegacyStagingScope};
use crate::storage::maintenance_legacy_guard::LegacyPhase;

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
