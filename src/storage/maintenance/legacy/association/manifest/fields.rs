use crate::storage::maintenance::collection::json::JsonToken;
use crate::storage::maintenance::legacy::association::Scanner;
use crate::storage::maintenance::legacy::association::{LegacyIssue, Span};

mod values;

#[derive(Default)]
pub(super) struct Fields {
    pub(super) seen: u8,
    pub(super) files: Option<Span>,
}

pub(super) fn record(
    scanner: &mut Scanner<'_>,
    facts: &mut Fields,
    index: Option<usize>,
    value: JsonToken,
) -> Result<(), LegacyIssue> {
    let Some(index) = index else {
        scanner.skip(value)?;
        return Ok(());
    };
    if facts.seen & (1 << index) != 0 {
        return Err(LegacyIssue::Unknown);
    }
    facts.seen |= 1 << index;
    values::record(scanner, facts, index, value)
}
