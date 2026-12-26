use super::{CodecIssue, RETIREMENT_FRAME_BYTES};
use crate::storage::maintenance::collection::journal::record::checksum_matches;

pub(super) fn check_layout(b: &[u8; RETIREMENT_FRAME_BYTES]) -> Result<(), CodecIssue> {
    if &b[..8] != b"CGLEAF01"
        || b[9..16].iter().any(|byte| *byte != 0)
        || b[456..480].iter().any(|byte| *byte != 0)
        || !valid_source_fields(b)
        || b[288] > 1
        || !checksum_matches(b)
    {
        return Err(CodecIssue::Corrupt);
    }
    Ok(())
}

fn valid_source_fields(b: &[u8; RETIREMENT_FRAME_BYTES]) -> bool {
    match b[321] {
        0 => b[322..456].iter().all(|byte| *byte == 0),
        1 => true,
        _ => false,
    }
}
