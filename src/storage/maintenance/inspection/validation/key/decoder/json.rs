mod next;
mod open;
mod unescaped;

use super::super::KeyBytes;
use super::escaped;
use crate::storage::maintenance::inspection::validation::span_reader::SpanReader;
use crate::storage::maintenance::inspection::validation::{ByteSource, Span, ValidationIssue};

pub(in crate::storage::maintenance::inspection::validation) struct Decoded<'a, S: ?Sized> {
    raw: SpanReader<'a, S>,
    pending: [u8; 4],
    at: usize,
    filled: usize,
    ended: bool,
}
