mod boundary;
mod fields;

use super::Span;

pub(super) struct Shape {
    pub(super) depth: usize,
    pub(super) canonical: Option<Span>,
    pub(super) pending: bool,
    prior: [Option<Span>; 127],
}

impl Shape {
    pub(super) fn new() -> Self {
        Self {
            depth: 1,
            canonical: None,
            pending: false,
            prior: [None; 127],
        }
    }
}
