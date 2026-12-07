use super::{validation, CleanupMemory, Key, Ordering, ValidationIssue};

pub(super) fn compare(
    left: &Key<'_>,
    right: &Key<'_>,
    memory: &CleanupMemory,
) -> Result<Ordering, ValidationIssue> {
    validation::key_stream_hash(left.source, left.span, left.encoding, 0, memory)?;
    validation::key_stream_hash(right.source, right.span, right.encoding, 0, memory)?;
    let mut ordering = Ordering::Equal;
    let mut a = [0; 256];
    let mut b = [0; 256];
    let mut offset = 0;
    let left_len = left.span.end - left.span.start;
    let right_len = right.span.end - right.span.start;
    while offset < left_len.max(right_len) {
        let n = left_len.saturating_sub(offset).min(a.len() as u64) as usize;
        let m = right_len.saturating_sub(offset).min(b.len() as u64) as usize;
        exact(left, offset, &mut a[..n])?;
        exact(right, offset, &mut b[..m])?;
        if ordering == Ordering::Equal {
            ordering = a[..n].cmp(&b[..m]);
        }
        offset += a.len() as u64;
    }
    Ok(ordering)
}

fn exact(key: &Key<'_>, offset: u64, bytes: &mut [u8]) -> Result<(), ValidationIssue> {
    if key.source.read_at(key.span.start + offset, bytes)? != bytes.len() {
        return Err(ValidationIssue::InvalidSpan);
    }
    Ok(())
}
