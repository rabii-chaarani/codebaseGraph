use super::{ByteSource, CleanupMemory, KeyEncoding, Span, ValidationIssue, Witnesses};
use crate::storage::maintenance::inspection::native_projection::{
    NativeStringLocator, NativeStringSource,
};
use crate::storage::maintenance::legacy::association::FileSource;

pub(super) fn read<T>(
    held: &Witnesses<'_>,
    (locator, span, json): (NativeStringLocator, Span, bool),
    memory: &CleanupMemory,
    read: impl FnOnce(&dyn ByteSource, Span, KeyEncoding) -> Result<T, ValidationIssue>,
) -> Result<T, ValidationIssue> {
    let stamp = held.db_stamp;
    stamp
        .recheck(held.database)
        .map_err(|_| ValidationIssue::Schema)?;
    let source = FileSource {
        file: held.database,
        len: stamp.len(),
    };
    let logical =
        NativeStringSource::new(&source, locator, memory).map_err(|_| ValidationIssue::Schema)?;
    let encoding = if json {
        KeyEncoding::JsonDecoded
    } else {
        KeyEncoding::NativeUtf8
    };
    let value = read(&logical, span, encoding)?;
    stamp
        .recheck(held.database)
        .map_err(|_| ValidationIssue::Schema)?;
    Ok(value)
}
