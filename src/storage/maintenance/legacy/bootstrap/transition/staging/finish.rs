mod proof;

use super::apply::advance;
use crate::storage::{
    locks::FixedControlError,
    maintenance::{
        collection::budget::{CleanupMemory, MutationGrant},
        legacy::{
            bootstrap::{
                with_closed_staging_source, LegacySourceOwner, PreparedLegacyStagingScope,
            },
            engine::LegacyStagingCohortDone,
            guard::LegacyPhase,
        },
    },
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
