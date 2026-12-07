mod escape;
mod validation;

use super::{reader::StringReader, ProjectionFailure};

pub(super) fn read_to(
    reader: &mut StringReader<'_>,
    span_end: u64,
    output: &mut [u8],
) -> Result<(), ProjectionFailure> {
    let mut written = 0usize;
    loop {
        let byte = reader.byte()?;
        if byte == b'"' {
            break;
        }
        let mut encoded = [0; 4];
        let bytes = escape::scalar(reader, byte, &mut encoded)?;
        let end = written
            .checked_add(bytes.len())
            .ok_or(ProjectionFailure::InvalidString)?;
        let available = output
            .get_mut(written..end)
            .ok_or(ProjectionFailure::InvalidString)?;
        available.copy_from_slice(bytes);
        written = end;
    }
    validation::verify_output(output, written, span_end, reader.consumed())
}
