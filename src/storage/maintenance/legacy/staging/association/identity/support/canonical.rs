use super::ValidationIssue;

pub(super) fn contains(
    out: &mut [u8; 256],
    source: &[u8],
    target: &[u8],
    kind: &[u8],
) -> Result<usize, ValidationIssue> {
    let size = 9usize
        .checked_add(source.len())
        .and_then(|n| n.checked_add(target.len()))
        .and_then(|n| n.checked_add(kind.len()))
        .and_then(|n| n.checked_add(2))
        .ok_or(ValidationIssue::Overflow)?;
    if size > out.len() {
        return Err(ValidationIssue::Schema);
    }
    let mut len = 0;
    for part in [b"Contains|".as_slice(), source, b"|", target, b"|", kind] {
        out[len..len + part.len()].copy_from_slice(part);
        len += part.len();
    }
    Ok(len)
}
