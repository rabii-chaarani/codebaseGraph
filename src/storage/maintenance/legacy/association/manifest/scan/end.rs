use super::{fields::Fields, LegacyIssue, Scanner};

const REQUIRED: u8 = 0b100111;

pub(super) fn verify(scanner: &mut Scanner<'_>, fields: &Fields) -> Result<(), LegacyIssue> {
    if fields.seen & REQUIRED != REQUIRED || scanner.reader.next_token()?.is_some() {
        return Err(LegacyIssue::Unknown);
    }
    Ok(())
}
