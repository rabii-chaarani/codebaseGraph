use super::{Binding, LegacyIssue, Rows, Scanner, TokenKind};
use crate::storage::maintenance::legacy::association::ManifestRecord;

mod fields;

#[derive(Default)]
struct Partition {
    seen: u8,
    entry: Option<ManifestRecord>,
}

pub(super) fn read(
    scanner: &mut Scanner<'_>,
    binding: &Binding<'_>,
    rows: &mut Rows<'_>,
) -> Result<(), LegacyIssue> {
    let mut partition = Partition::default();
    loop {
        let key = scanner.token()?;
        if key.kind == TokenKind::ObjectEnd {
            break;
        }
        fields::read(scanner, binding, rows, &mut partition, key)?;
    }
    if partition.seen != 7 {
        return Err(LegacyIssue::Unknown);
    }
    Ok(())
}
