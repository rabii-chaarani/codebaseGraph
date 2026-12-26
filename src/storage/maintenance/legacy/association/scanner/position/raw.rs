use crate::storage::maintenance::inspection::validation::ByteSource;
use crate::storage::maintenance::inspection::validation::Span;
use crate::storage::maintenance::legacy::association::LegacyIssue;

pub(in crate::storage::maintenance::legacy::association) fn raw_equal(
    source: &dyn ByteSource,
    s: Span,
    bytes: &[u8],
) -> Result<bool, LegacyIssue> {
    if s.end.checked_sub(s.start) != Some(bytes.len() as u64) {
        return Ok(false);
    }
    let mut buf = [0; 256];
    let mut offset = 0;
    while offset < bytes.len() {
        let n = (bytes.len() - offset).min(buf.len());
        let got = source.read_at(s.start + offset as u64, &mut buf[..n])?;
        if got != n || buf[..n] != bytes[offset..offset + n] {
            return Ok(false);
        }
        offset += n;
    }
    Ok(true)
}
