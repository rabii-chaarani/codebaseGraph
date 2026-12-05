use super::CodecIssue;

pub(super) fn check_key(name: &[u8], key: &[u8]) -> Result<(), CodecIssue> {
    let digits = b"0123456789abcdef";
    for (i, key) in key.iter().enumerate() {
        if name[5 + i * 2] != digits[(key >> 4) as usize]
            || name[6 + i * 2] != digits[(key & 15) as usize]
        {
            return Err(CodecIssue::Corrupt);
        }
    }
    Ok(())
}
