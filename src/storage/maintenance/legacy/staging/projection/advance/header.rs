use super::super::super::{recheck, Source};
use super::super::{StagingPayloadCertificate, StagingProjectionCheckpoint};
use super::StagingIssue;

pub(super) fn complete(
    checkpoint: &StagingProjectionCheckpoint,
    source: &Source<'_>,
    cancel: &dyn Fn() -> bool,
) -> Result<StagingPayloadCertificate, StagingIssue> {
    let digest = super::super::super::source_digest::payload(source, cancel)?;
    recheck(checkpoint.row.stamp, source.file)?;
    Ok(StagingPayloadCertificate {
        row: checkpoint.row,
        digest,
        rows: checkpoint.rows,
        witness_chain: checkpoint.chain,
        source_context: checkpoint.source_context,
    })
}
