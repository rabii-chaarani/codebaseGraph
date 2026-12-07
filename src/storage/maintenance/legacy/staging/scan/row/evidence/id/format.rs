use super::super::super::super::super::table_name;
use super::super::StagingPayloadKind;
use super::{StagingIssue, StagingRowWitness};

pub(super) fn expected(
    row: &StagingRowWitness,
    sha: &[u8],
    expected: &mut [u8; 64],
) -> Result<usize, StagingIssue> {
    let prefix = if row.profile.kind == StagingPayloadKind::Edge {
        b"edge".as_slice()
    } else {
        table_name(row.profile.table)
            .ok_or(StagingIssue::Unknown)?
            .as_bytes()
    };
    if prefix.len() + 21 > expected.len() {
        return Err(StagingIssue::Unknown);
    }
    expected[..prefix.len()].copy_from_slice(prefix);
    expected[prefix.len()] = b':';
    for (i, b) in sha[..10].iter().enumerate() {
        expected[prefix.len() + 1 + i * 2] = b"0123456789abcdef"[(b >> 4) as usize];
        expected[prefix.len() + 2 + i * 2] = b"0123456789abcdef"[(b & 15) as usize];
    }
    Ok(prefix.len() + 21)
}
