use super::super::StagingIssue;
use super::number::{get64, put64};
use crate::storage::maintenance::inspection::validation::Span;

pub(super) fn decode<const N: usize>(
    bytes: &[u8],
    file_len: u64,
) -> Result<[Span; N], StagingIssue> {
    let mut fields = [Span::default(); N];
    for (i, span) in fields.iter_mut().enumerate() {
        span.start = get64(&bytes[i * 16..]);
        span.end = get64(&bytes[i * 16 + 8..]);
        if span.start > span.end || span.end > file_len {
            return Err(StagingIssue::Unknown);
        }
    }
    Ok(fields)
}

pub(super) fn encode(out: &mut [u8], spans: &[Span]) {
    for (index, span) in spans.iter().enumerate() {
        put64(&mut out[index * 16..], span.start);
        put64(&mut out[index * 16 + 8..], span.end);
    }
}
