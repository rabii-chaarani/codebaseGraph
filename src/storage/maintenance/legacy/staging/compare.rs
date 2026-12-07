mod encoding;
mod window;

use super::{ByteSource, Span, StagingIssue};
use std::cmp::Ordering;

pub(super) fn compare_ascii(
    left: &dyn ByteSource,
    a: Span,
    right: &dyn ByteSource,
    b: Span,
) -> Result<Ordering, StagingIssue> {
    let mut order = Ordering::Equal;
    let mut index = 0u64;
    let mut x = [0; 128];
    let mut y = [0; 128];
    let left = window::Ascii::new(left, a)?;
    let right = window::Ascii::new(right, b)?;
    while index < left.len.max(right.len) {
        let before = left.read(index, &mut x)?;
        let after = right.read(index, &mut y)?;
        encoding::validate(before, after)?;
        if order == Ordering::Equal {
            order = before.cmp(after);
        }
        index = index.checked_add(128).ok_or(StagingIssue::Unknown)?;
    }
    Ok(order)
}
