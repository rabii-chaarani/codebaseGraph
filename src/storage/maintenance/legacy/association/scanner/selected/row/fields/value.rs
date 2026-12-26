use super::{Fields, JsonToken, LegacyIssue, Scanner};

pub(super) fn record(
    scanner: &mut Scanner<'_>,
    key: JsonToken,
    fields: &mut Fields,
    edge: bool,
) -> Result<(), LegacyIssue> {
    let index = scanner.field(key, super::schema::names(edge))?;
    let value = scanner.token()?;
    if let Some(index) = index {
        if fields[index].is_some() {
            return Err(LegacyIssue::Unknown);
        }
        fields[index] = Some(if index == 7 {
            scanner.metadata_key(value)?
        } else {
            scanner.string(value)?
        });
    } else {
        scanner.skip(value)?;
    }
    Ok(())
}
