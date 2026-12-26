use super::LegacyIssue;

pub(super) fn encode(
    source: &[u8],
    target: &[u8],
    role: &[u8],
) -> Result<([u8; 256], usize), LegacyIssue> {
    let mut key = [0; 256];
    let mut length = 0;
    for part in [b"Contains|".as_slice(), source, b"|", target, b"|", role] {
        let end = length + part.len();
        if end > key.len() {
            return Err(LegacyIssue::Unknown);
        }
        key[length..end].copy_from_slice(part);
        length = end;
    }
    Ok((key, length))
}
