use super::{JsonToken, LegacyIssue, Scanner};

pub(super) fn read(
    scanner: &mut Scanner<'_>,
    index: usize,
    value: JsonToken,
) -> Result<(), LegacyIssue> {
    match index {
        7..=10 => {
            scanner.strings(value, index >= 9)?;
        }
        11 => {
            scanner.string(value)?;
        }
        _ => unreachable!(),
    }
    Ok(())
}
