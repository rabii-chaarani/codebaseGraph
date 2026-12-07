use super::{JsonToken, LegacyIssue, Scanner, Span};

pub(super) fn inspect(
    scanner: &mut Scanner<'_>,
    key: JsonToken,
    canonical: &mut Option<Span>,
) -> Result<(), LegacyIssue> {
    let field = scanner.field(key, &["canonical_key"])?;
    let value = scanner.token()?;
    if field.is_none() {
        scanner.skip(value)?;
        return Ok(());
    }
    if canonical.is_some() {
        return Err(LegacyIssue::Unknown);
    }
    *canonical = Some(scanner.string(value)?);
    Ok(())
}
