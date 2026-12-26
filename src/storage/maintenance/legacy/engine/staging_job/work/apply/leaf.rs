use super::super::super::super::staging::PreparedStagingLeaf;
use super::super::StagingJob;
use super::{invalid, CleanupMemory, FixedControlError, MutationGrant};

pub(super) fn unlink(
    job: &mut StagingJob,
    leaf: &PreparedStagingLeaf,
    grant: &mut MutationGrant,
    memory: &CleanupMemory,
) -> Result<(), FixedControlError> {
    leaf.with_admitted(
        &mut job.scope,
        job.owner.as_ref().ok_or_else(invalid)?,
        grant,
        3,
        memory,
        &mut |actual, grant| {
            grant.check_time()?;
            actual
                .source_parent()
                .unlink_file(actual.name(), actual.payload_identity())?;
            grant.check_time()?;
            actual.source_parent().sync_namespace()?;
            Ok(())
        },
    )
}
