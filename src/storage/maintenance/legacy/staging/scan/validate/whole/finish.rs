use super::super::super::super::recheck;
use super::{Scanner, StagingIssue, StagingPayloadCertificate, StagingRowWitness};

pub(super) fn certificate(
    mut scan: Scanner<'_>,
    row: StagingRowWitness,
    source_context: [u8; 32],
    rows: u64,
    witness_chain: [u8; 32],
) -> Result<StagingPayloadCertificate, StagingIssue> {
    if scan.reader.next_token()?.is_some() {
        return Err(StagingIssue::Unknown);
    }
    let (digest, _) = scan.reader.finish()?;
    if rows == 0 {
        return Err(StagingIssue::Unknown);
    }
    recheck(row.stamp, scan.source.file)?;
    if (scan.cancel)() {
        return Err(StagingIssue::Cancelled);
    }
    Ok(StagingPayloadCertificate {
        row,
        digest,
        rows,
        witness_chain,
        source_context,
    })
}
