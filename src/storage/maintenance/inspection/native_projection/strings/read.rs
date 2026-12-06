use super::super::{scalar, ByteSource, NativeDataScratch, NativeUnknown, ValidationIssue};
use super::NativeStringLocator;
use std::cell::RefCell;

pub(super) fn locator_bytes<S: ByteSource + ?Sized>(
    source: &S,
    locator: NativeStringLocator,
    scratch: &RefCell<NativeDataScratch>,
    offset: u64,
    out: &mut [u8],
) -> Result<usize, ValidationIssue> {
    let remaining = locator
        .length
        .checked_sub(offset)
        .ok_or(ValidationIssue::InvalidSpan)?;
    let count = remaining.min(out.len() as u64) as usize;
    let mut scratch = scratch.borrow_mut();
    let metadata = locator.metadata();
    for (index, byte) in out[..count].iter_mut().enumerate() {
        let ordinal = locator.start + offset + index as u64;
        *byte = scalar(source, &mut scratch, metadata, 8, ordinal).map_err(validation_issue)? as u8;
    }
    Ok(count)
}

fn validation_issue(issue: NativeUnknown) -> ValidationIssue {
    match issue {
        NativeUnknown::Source(error) => error,
        NativeUnknown::Overflow => ValidationIssue::Overflow,
        _ => ValidationIssue::Schema,
    }
}
