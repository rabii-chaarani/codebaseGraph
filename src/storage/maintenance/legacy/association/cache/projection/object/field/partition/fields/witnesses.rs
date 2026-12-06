use super::{Binding, JsonToken, LegacyIssue, Rows, Scanner};
use crate::storage::maintenance::legacy::association::ManifestRecord;

pub(super) fn emit(
    scanner: &mut Scanner<'_>,
    binding: &Binding<'_>,
    rows: &mut Rows<'_>,
    entry: Option<ManifestRecord>,
    value: JsonToken,
    edges: bool,
) -> Result<(), LegacyIssue> {
    let entry = entry.ok_or(LegacyIssue::Unknown)?;
    scanner.selected_array(
        value,
        edges,
        entry,
        binding.stamp,
        binding.repository,
        binding.label,
        rows.ordinal,
        rows.emit,
    )
}
