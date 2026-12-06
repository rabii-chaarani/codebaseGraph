mod exact;
mod output;
mod reader;

pub(super) use self::exact::decode_projected_string;

use super::{config::StringSpan, ProjectionFailure};
use std::fs::File;

pub(super) fn decode_string_into(
    file: &File,
    span: StringSpan,
    output: &mut [u8],
) -> Result<(), ProjectionFailure> {
    if span.end < span.start || span.decoded_bytes != output.len() as u64 {
        return Err(ProjectionFailure::InvalidString);
    }
    let mut reader = reader::StringReader::new(file, span.start, span.end)?;
    if reader.byte()? != b'"' {
        return Err(ProjectionFailure::InvalidString);
    }
    output::read_to(&mut reader, span.end, output)
}
