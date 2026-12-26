use super::{record::Entry, JsonToken, LegacyIssue, Mode, Scanner};

mod values;

const NAMES: [&str; 12] = [
    "path",
    "content_hash",
    "language",
    "partition_id",
    "artifact_key",
    "node_count",
    "edge_count",
    "node_ids",
    "edge_ids",
    "node_types",
    "edge_types",
    "materialized_at",
];

pub(super) fn read(
    scanner: &mut Scanner<'_>,
    entry: &mut Entry,
    mode: Mode,
    key: JsonToken,
) -> Result<(), LegacyIssue> {
    let names = match mode {
        Mode::Manifest => &NAMES[..],
        Mode::Cache => &NAMES[..7],
    };
    let index = scanner.field(key, names)?;
    let value = scanner.token()?;
    let Some(index) = index else {
        scanner.skip(value)?;
        return Ok(());
    };
    // Historical cache entries permit repeated row counts. Their final values
    // still have to match the source manifest and the decoded arrays.
    let unique = matches!(mode, Mode::Manifest) || index <= 4;
    if unique && entry.seen & (1 << index) != 0 {
        return Err(LegacyIssue::Unknown);
    }
    entry.seen |= 1 << index;
    values::read(scanner, entry, index, value)
}
