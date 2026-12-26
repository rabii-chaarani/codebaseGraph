mod applies;
mod previous;
mod window;

use super::super::CursorAddress;

pub(super) struct Applies<'a> {
    pub(super) kind: u8,
    pub(super) after: Option<CursorAddress>,
    pub(super) pass: u8,
    pub(super) previous: &'a [u8],
}
