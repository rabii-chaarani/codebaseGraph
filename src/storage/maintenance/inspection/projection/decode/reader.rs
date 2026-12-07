mod bytes;
mod hexadecimal;
mod span;

use crate::storage::maintenance::inspection::projection::reader::SpanReader;

pub(super) struct StringReader<'a> {
    input: SpanReader<'a>,
    buffer: [u8; 512],
    cursor: usize,
    filled: usize,
}
