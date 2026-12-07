use super::{Binding, LegacyIssue, Rows, Scanner};
use crate::storage::maintenance::collection::json::TokenKind;

mod field;

pub(super) fn read(
    scanner: &mut Scanner<'_>,
    binding: &Binding<'_>,
    rows: &mut Rows<'_>,
) -> Result<(), LegacyIssue> {
    if scanner.token()?.kind != TokenKind::ObjectStart {
        return Err(LegacyIssue::Unknown);
    }
    let mut partition = false;
    loop {
        let key = scanner.token()?;
        if key.kind == TokenKind::ObjectEnd {
            break;
        }
        field::read(scanner, binding, rows, key, &mut partition)?;
    }
    if !partition {
        return Err(LegacyIssue::Unknown);
    }
    Ok(())
}
