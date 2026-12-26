use super::super::super::super::{connector::project_csv, StagingPayloadKind};
use super::super::{header, json};
use super::{
    CleanupMemory, Source, StagingIssue, StagingProjectionBatch, StagingProjectionCheckpoint,
};

pub(super) fn populate(
    batch: &mut StagingProjectionBatch,
    checkpoint: &mut StagingProjectionCheckpoint,
    source: &Source<'_>,
    memory: &CleanupMemory,
    cancel: &dyn Fn() -> bool,
) -> Result<(), StagingIssue> {
    if checkpoint.stage == 1 {
        batch.certificate = Some(header::complete(checkpoint, source, cancel)?);
        checkpoint.stage = 2;
    } else if checkpoint.row.profile.kind == StagingPayloadKind::Connector {
        project_csv(source, checkpoint, &mut batch.rows, memory, cancel)?;
    } else {
        json::project(source, checkpoint, &mut batch.rows, memory, cancel)?;
    }
    Ok(())
}
