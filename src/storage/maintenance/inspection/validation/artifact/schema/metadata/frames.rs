use crate::storage::maintenance::inspection::validation::{
    JsonToken, Span, TokenKind, ValidationIssue,
};

mod enter;
mod state;

pub(super) struct Nesting<'a> {
    objects: &'a mut [Option<u64>; 127],
    previous: &'a mut [Option<Span>; 127],
    depth: usize,
}
