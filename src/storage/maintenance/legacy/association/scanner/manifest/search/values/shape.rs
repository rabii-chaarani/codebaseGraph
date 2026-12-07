use super::{JsonToken, LegacyIssue, Scanner};

pub(super) fn read(
    scanner: &mut Scanner<'_>,
    index: usize,
    value: JsonToken,
) -> Result<(), LegacyIssue> {
    match index {
        0 => {
            scanner.string(value)?;
        }
        2 => {
            scanner.strings(value, true)?;
        }
        _ => {
            scanner.uint(value)?;
        }
    }
    Ok(())
}
