mod proof;

use super::apply::advance;
use crate::storage::locks::FixedControlError;
use crate::storage::maintenance::legacy::bootstrap::with_closed_staging_source;
use crate::storage::maintenance::legacy::engine::LegacyStagingCohortDone;
use crate::storage::maintenance::legacy::guard::LegacyPhase;
use {
    crate::storage::maintenance::collection::budget::CleanupMemory,
    crate::storage::maintenance::collection::budget::MutationGrant,
};
use {
    crate::storage::maintenance::legacy::bootstrap::LegacySourceOwner,
    crate::storage::maintenance::legacy::bootstrap::PreparedLegacyStagingScope,
};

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
