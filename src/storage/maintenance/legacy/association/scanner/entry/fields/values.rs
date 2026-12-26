use super::{Entry, JsonToken, LegacyIssue, Scanner};

mod extra;

pub(super) fn read(
    scanner: &mut Scanner<'_>,
    entry: &mut Entry,
    index: usize,
    value: JsonToken,
) -> Result<(), LegacyIssue> {
    match index {
        0..=3 => entry.strings[index] = scanner.string(value)?,
        4 => entry.key = scanner.key(value)?,
        5..=6 => entry.counts[index - 5] = scanner.uint(value)?,
        _ => return extra::read(scanner, index, value),
    }
    Ok(())
}
