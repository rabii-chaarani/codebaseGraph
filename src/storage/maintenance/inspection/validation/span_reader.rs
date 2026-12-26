use crate::storage::maintenance::inspection::validation::{ByteSource, Span, ValidationIssue};

mod adapter;
mod construct;
mod position;

pub(super) struct SpanReader<'a, S: ?Sized> {
    source: &'a S,
    offset: u64,
    end: u64,
    bytes: [u8; 256],
    at: usize,
    filled: usize,
}
