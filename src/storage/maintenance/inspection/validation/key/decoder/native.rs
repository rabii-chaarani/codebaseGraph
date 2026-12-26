mod next;
mod open;

use super::super::KeyBytes;
use super::utf8;
use crate::storage::maintenance::inspection::validation::span_reader::SpanReader;
use crate::storage::maintenance::inspection::validation::{ByteSource, Span, ValidationIssue};

pub(in super::super) struct NativeUtf8<'a, S: ByteSource + ?Sized> {
    raw: SpanReader<'a, S>,
    carry: [u8; 4],
    at: usize,
    filled: usize,
}
