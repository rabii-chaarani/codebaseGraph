use super::{decode_string_into, File, ProjectionFailure, StringSpan};
use {
    crate::storage::locks::FixedFileStamp,
    crate::storage::maintenance::collection::budget::CleanupMemory,
    crate::storage::maintenance::collection::budget::ReservedBytes,
    crate::storage::maintenance::collection::budget::ResourceLimit,
};

/// Reserve exact decoded storage BEFORE allocating; long relevant values return
/// the account's typed limit, never truncation or a global control-file cutoff.
pub(in crate::storage::maintenance::inspection::projection) fn decode_projected_string(
    file: &File,
    source: &FixedFileStamp,
    span: StringSpan,
    memory: &CleanupMemory,
) -> Result<ReservedBytes, ProjectionFailure> {
    let _floor = memory.reserve(1024)?;
    source
        .recheck(file)
        .map_err(|_| ProjectionFailure::Changed)?;
    let len = usize::try_from(span.decoded_bytes).map_err(|_| ResourceLimit::ArithmeticOverflow)?;
    let mut bytes = memory.reserve(len)?.bytes(len)?;
    decode_string_into(file, span, bytes.as_mut_slice())?;
    source
        .recheck(file)
        .map_err(|_| ProjectionFailure::Changed)?;
    Ok(bytes)
}
