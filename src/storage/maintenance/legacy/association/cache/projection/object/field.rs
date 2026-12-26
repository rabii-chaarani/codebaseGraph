use super::{Binding, LegacyIssue, Rows, Scanner, TokenKind};
use crate::storage::maintenance::collection::json::JsonToken;

mod partition;

pub(super) fn read(
    scanner: &mut Scanner<'_>,
    binding: &Binding<'_>,
    rows: &mut Rows<'_>,
    key: JsonToken,
    partition: &mut bool,
) -> Result<(), LegacyIssue> {
    let selected = scanner.field(key, &["partition"])?;
    let value = scanner.token()?;
    if selected.is_none() {
        scanner.skip(value)?;
        return Ok(());
    }
    if *partition || value.kind != TokenKind::ObjectStart {
        return Err(LegacyIssue::Unknown);
    }
    *partition = true;
    partition::read(scanner, binding, rows)
}
