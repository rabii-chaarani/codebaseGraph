mod choose;
mod next;
mod start;

use super::super::super::CursorAddress;
use super::{CandidateError, RootedDirectory, Search};

pub(super) struct Selection<'a> {
    after: Option<CursorAddress>,
    cancel: &'a dyn Fn() -> bool,
    kind: u8,
    pass: u8,
    previous: [u8; 255],
    length: usize,
    scratch: [u8; 4096],
}
