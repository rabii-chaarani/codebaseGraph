use super::{Binding, LegacyIssue, Partition, Rows, Scanner};
use crate::storage::maintenance::collection::json::JsonToken;

mod entry;
mod witnesses;

pub(super) fn read(
    scanner: &mut Scanner<'_>,
    binding: &Binding<'_>,
    rows: &mut Rows<'_>,
    partition: &mut Partition,
    key: JsonToken,
) -> Result<(), LegacyIssue> {
    let index = scanner.field(key, &["entry", "nodes", "edges"])?;
    let value = scanner.token()?;
    let index = index.ok_or(LegacyIssue::Unknown)?;
    if partition.seen & (1 << index) != 0 {
        return Err(LegacyIssue::Unknown);
    }
    partition.seen |= 1 << index;
    match index {
        0 => partition.entry = Some(entry::verify(scanner, binding, value)?),
        1 | 2 => witnesses::emit(scanner, binding, rows, partition.entry, value, index == 2)?,
        _ => unreachable!(),
    }
    Ok(())
}
