use super::super::KeyBytes;
use crate::storage::maintenance::inspection::validation::ValidationIssue;
use std::cmp::Ordering;

pub(super) fn compare_complete<A: KeyBytes, B: KeyBytes>(
    mut left: A,
    mut right: B,
) -> Result<Ordering, ValidationIssue> {
    let mut ordering = Ordering::Equal;
    loop {
        let pair = (left.next_key_byte()?, right.next_key_byte()?);
        if pair == (None, None) {
            return Ok(ordering);
        }
        // Ordering is decided by the first difference, but both complete spans
        // must still validate before that ordering can become a successful fact.
        if ordering == Ordering::Equal {
            ordering = pair.0.cmp(&pair.1);
        }
    }
}
