use super::{Fields, JsonToken, LegacyIssue, Scanner};

mod shape;

pub(super) fn record(
    scanner: &mut Scanner<'_>,
    facts: &mut Fields,
    index: usize,
    value: JsonToken,
) -> Result<(), LegacyIssue> {
    match index {
        0 => shape::version(scanner, value)?,
        1..=3 => shape::text(scanner, value, index == 3)?,
        4 => scanner.search_backend(value)?,
        5 => facts.files = Some(shape::files(scanner, value)?),
        _ => unreachable!(),
    }
    Ok(())
}
