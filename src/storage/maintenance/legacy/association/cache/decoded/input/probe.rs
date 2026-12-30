use super::*;
pub(in crate::storage::maintenance::legacy::association::cache::decoded) fn compressed(
    physical: &dyn ByteSource,
) -> Result<bool, ValidationIssue> {
    let mut magic = [0; 4];
    let mut at = 0;
    while at < magic.len() {
        let n = physical.read_at(at as u64, &mut magic[at..])?;
        if n == 0 {
            return Ok(false);
        }
        at += n;
    }
    Ok(magic == MAGIC)
}
