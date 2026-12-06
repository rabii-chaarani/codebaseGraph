use super::{Binding, JsonToken, LegacyIssue, Scanner};
use crate::storage::maintenance::inspection::validation::compare_decoded_spans;
use crate::storage::maintenance::legacy::association::ManifestRecord;
use std::cmp::Ordering;

pub(super) fn verify(
    scanner: &mut Scanner<'_>,
    binding: &Binding<'_>,
    value: JsonToken,
) -> Result<ManifestRecord, LegacyIssue> {
    let actual = scanner.cache_entry(value)?;
    let expected = binding.expected;
    if actual.key != binding.key || actual.nodes != expected.nodes || actual.edges != expected.edges
    {
        return Err(LegacyIssue::Unknown);
    }
    for (actual, expected) in [
        (actual.path, expected.path),
        (actual.hash, expected.hash),
        (actual.language, expected.language),
        (actual.partition, expected.partition),
    ] {
        if compare_decoded_spans(
            scanner.source,
            actual,
            binding.manifest,
            expected,
            scanner.memory,
        )? != Ordering::Equal
        {
            return Err(LegacyIssue::Unknown);
        }
    }
    Ok(actual)
}
