use super::super::super::recheck;
use super::{Csv, Source, StagingIssue, StagingPayloadCertificate, StagingRowWitness};
use sha2::Digest;

pub(super) fn certificate(
    source: &Source<'_>,
    template: StagingRowWitness,
    source_context: [u8; 32],
    csv: Csv<'_>,
    rows: u64,
    witness_chain: [u8; 32],
    cancel: &dyn Fn() -> bool,
) -> Result<StagingPayloadCertificate, StagingIssue> {
    recheck(template.stamp, source.file)?;
    if cancel() {
        return Err(StagingIssue::Cancelled);
    }
    Ok(StagingPayloadCertificate {
        row: template,
        digest: csv.hash.finalize().into(),
        rows,
        witness_chain,
        source_context,
    })
}
