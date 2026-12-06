use super::{get_u64, LegacyIssue, Span, LEGACY_CHECKPOINT_BYTES};

pub(super) fn read(bytes: &[u8; LEGACY_CHECKPOINT_BYTES]) -> Result<Option<Span>, LegacyIssue> {
    if bytes[10] == 1 {
        return Ok(Some(Span {
            start: get_u64(&bytes[760..]),
            end: get_u64(&bytes[768..]),
        }));
    }
    if bytes[760..776].iter().any(|b| *b != 0) {
        return Err(LegacyIssue::Unknown);
    }
    Ok(None)
}

pub(super) fn verify(previous: Option<Span>, manifest_len: u64) -> Result<(), LegacyIssue> {
    if previous.is_some_and(|span| span.start >= span.end || span.end > manifest_len) {
        return Err(LegacyIssue::Unknown);
    }
    Ok(())
}
