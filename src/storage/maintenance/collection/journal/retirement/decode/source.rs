mod identity;

use super::{CodecIssue, RETIREMENT_FRAME_BYTES};

pub(super) fn check_source_name(b: &[u8; RETIREMENT_FRAME_BYTES]) -> Result<(), CodecIssue> {
    if b[321] == 1 {
        let name = &b[322..456];
        if &name[..5] != b".tmp-"
            || name[69] != b'-'
            || !name[5..69]
                .iter()
                .chain(name[70..].iter())
                .all(|c| c.is_ascii_digit() || (b'a'..=b'f').contains(c))
        {
            return Err(CodecIssue::Corrupt);
        }
        identity::check_key(name, &b[40..72])?;
    }
    Ok(())
}
