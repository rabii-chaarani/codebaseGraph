mod proof;

use super::apply::advance;
use crate::storage::locks::FixedControlError;
use crate::storage::maintenance_budget::{CleanupMemory, MutationGrant};
use crate::storage::maintenance_legacy_bootstrap::with_closed_staging_source;
use crate::storage::maintenance_legacy_bootstrap::{LegacySourceOwner, PreparedLegacyStagingScope};
use crate::storage::maintenance_legacy_engine::LegacyStagingCohortDone;
use crate::storage::maintenance_legacy_guard::LegacyPhase;

pub(crate) fn finish_legacy_staging_cohort(
    prepared: &mut PreparedLegacyStagingScope,
    owner: &mut LegacySourceOwner,
    done: &LegacyStagingCohortDone,
    grant: &mut MutationGrant,
    memory: &CleanupMemory,
) -> Result<(), FixedControlError> {
    proof::verify(owner, done)?;
    with_closed_staging_source(prepared, owner, grant, memory, &mut |authority, grant| {
        grant.take_entry()?;
        done.directory_stamp()
            .recheck(&authority.staging_directory().pin_handle()?)?;
        Ok(())
    })?;
    advance(prepared, owner, LegacyPhase::Removed, grant, memory)
}
