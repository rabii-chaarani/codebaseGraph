use super::super::Span;

pub(in crate::ci) fn masked_equal(
    old: &[u8],
    old_spans: &[Span],
    new: &[u8],
    new_spans: &[Span],
) -> bool {
    if old_spans.len() != new_spans.len() {
        return false;
    }
    fn masked(bytes: &[u8], spans: &[Span]) -> Option<Vec<u8>> {
        let mut spans = spans.to_vec();
        spans.sort_by_key(|span| span.start);
        let mut out = Vec::new();
        let mut cursor = 0;
        for span in spans {
            if span.start < cursor || span.end < span.start || span.end > bytes.len() {
                return None;
            }
            out.extend_from_slice(&bytes[cursor..span.start]);
            out.extend_from_slice(b"<VERSION>");
            cursor = span.end;
        }
        out.extend_from_slice(&bytes[cursor..]);
        Some(out)
    }
    masked(old, old_spans).is_some_and(|old| masked(new, new_spans).is_some_and(|new| old == new))
}
