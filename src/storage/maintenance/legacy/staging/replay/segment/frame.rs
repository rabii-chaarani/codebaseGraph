use super::super::super::STAGING_ROW_BYTES;
use super::super::{StagingIssue, StagingRowWitness};

pub(super) fn encode(
    address: &StagingRowWitness,
    ordinal: u64,
    row: &StagingRowWitness,
) -> Result<[u8; STAGING_ROW_BYTES], StagingIssue> {
    if !same_address(address, row) || row.ordinal != ordinal {
        return Err(StagingIssue::Unknown);
    }
    let mut bytes = [0; STAGING_ROW_BYTES];
    row.encode(&mut bytes);
    StagingRowWitness::decode(&bytes)?;
    Ok(bytes)
}

fn same_address(a: &StagingRowWitness, b: &StagingRowWitness) -> bool {
    a.parent == b.parent
        && a.name_len == b.name_len
        && a.name == b.name
        && a.profile == b.profile
        && a.stamp == b.stamp
}
