use super::{Facts, LegacyIssue, Span};
use crate::storage::maintenance::legacy::association::{json_literal, same_json};

pub(super) fn literal(facts: &Facts<'_>, span: Span, expected: &[u8]) -> Result<(), LegacyIssue> {
    if !json_literal(facts.bytes, span, expected, facts.memory)? {
        return Err(LegacyIssue::Unknown);
    }
    Ok(())
}

pub(super) fn same(facts: &Facts<'_>, left: Span, right: Span) -> Result<(), LegacyIssue> {
    if !same_json(facts.bytes, left, right, facts.memory)? {
        return Err(LegacyIssue::Unknown);
    }
    Ok(())
}
