use super::ProjectionFailure;

pub(super) fn verify_output(
    output: &[u8],
    written: usize,
    span_end: u64,
    consumed: u64,
) -> Result<(), ProjectionFailure> {
    if written != output.len() || consumed != span_end || std::str::from_utf8(output).is_err() {
        return Err(ProjectionFailure::InvalidString);
    }
    Ok(())
}
