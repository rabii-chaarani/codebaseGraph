use super::{File, ProjectionFailure};
use {
    crate::storage::maintenance::collection::json::JsonToken,
    crate::storage::maintenance::inspection::projection::reader::SpanReader,
};

pub(super) fn require_bounded_parser() -> Result<(), ProjectionFailure> {
    // The pinned Number parser is incremental. Arbitrary precision would
    // allocate entire literals. Detect that mode with a fixed probe.
    if serde_json::from_str::<serde_json::Number>("1e9999").is_ok() {
        return Err(ProjectionFailure::UnsupportedNumericMode);
    }
    Ok(())
}

pub(super) fn number(
    file: &File,
    token: JsonToken,
) -> Result<serde_json::Number, ProjectionFailure> {
    serde_json::from_reader(SpanReader::new(file, token.start, token.end)?)
        .map_err(|_| ProjectionFailure::InvalidNumber)
}
