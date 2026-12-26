use super::{get_u64, LegacyIssue, LegacyProjectedFact, Span};

pub(super) fn read(row: &[u8], rows: u64, len: u64) -> Result<LegacyProjectedFact, LegacyIssue> {
    let domain = get_u64(row);
    let ordinal = get_u64(&row[8..]);
    if !(1..=4).contains(&domain) || ordinal >= rows {
        return Err(LegacyIssue::Unknown);
    }
    let mut fields = [Span::default(); 5];
    for (index, span) in fields.iter_mut().enumerate() {
        span.start = get_u64(&row[16 + index * 16..]);
        span.end = get_u64(&row[24 + index * 16..]);
        if span.start >= span.end || span.end > len {
            return Err(LegacyIssue::Unknown);
        }
    }
    Ok(LegacyProjectedFact {
        domain,
        ordinal,
        fields,
    })
}
