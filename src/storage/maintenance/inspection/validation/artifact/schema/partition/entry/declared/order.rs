use crate::storage::maintenance::inspection::validation::{
    compare, ByteSource, Span, ValidationIssue,
};

use std::cmp::Ordering;

pub(super) fn id<S: ByteSource + ?Sized>(
    source: &S,
    previous: Option<Span>,
    next: Span,
) -> Result<(), ValidationIssue> {
    if let Some(previous) = previous {
        if compare(source, previous, next)? == Ordering::Greater {
            return Err(ValidationIssue::RawRowsDiffer);
        }
    }
    Ok(())
}

pub(super) fn kind<S: ByteSource + ?Sized>(
    source: &S,
    previous: Option<Span>,
    next: Span,
) -> Result<(), ValidationIssue> {
    if let Some(previous) = previous {
        if compare(source, previous, next)? != Ordering::Less {
            return Err(ValidationIssue::NonProducer);
        }
    }
    Ok(())
}
