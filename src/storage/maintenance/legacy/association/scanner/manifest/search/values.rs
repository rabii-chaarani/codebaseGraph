use super::{JsonToken, LegacyIssue, Scanner};

mod shape;

const FIELDS: [&str; 6] = [
    "backend",
    "format_version",
    "files",
    "document_count",
    "term_count",
    "total_tokens",
];

pub(super) fn read(
    scanner: &mut Scanner<'_>,
    key: JsonToken,
    seen: &mut u8,
) -> Result<(), LegacyIssue> {
    let field = scanner.field(key, &FIELDS)?;
    let value = scanner.token()?;
    let Some(index) = field else {
        scanner.skip(value)?;
        return Ok(());
    };
    if *seen & (1 << index) != 0 {
        return Err(LegacyIssue::Unknown);
    }
    *seen |= 1 << index;
    shape::read(scanner, index, value)
}
