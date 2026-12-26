mod address;

use super::CodecIssue;
use crate::storage::maintenance::collection::journal::record::checksum_matches;

pub(super) fn check_layout(b: &[u8; 512]) -> Result<(), CodecIssue> {
    if &b[..8] != b"CGBKR001"
        || !(1..=4).contains(&b[8])
        || b[9..16]
            .iter()
            .chain(b[361..480].iter())
            .any(|byte| *byte != 0)
        || !address::valid_name(b)
        || b[200..232].iter().all(|byte| *byte == 0)
        || !checksum_matches(b)
    {
        return Err(CodecIssue::Corrupt);
    }
    Ok(())
}
