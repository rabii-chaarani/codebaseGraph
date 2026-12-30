use super::{ByteSource, CleanupMemory, KeyEncoding, Span, ValidationIssue, Witnesses};
use crate::storage::maintenance::legacy::association::{
    cache::source::CacheKeySource, FixedFileStamp,
};

pub(super) fn read<T>(
    held: &Witnesses<'_>,
    (key, stamp, span, logical_len): ([u8; 32], FixedFileStamp, Span, Option<u64>),
    memory: &CleanupMemory,
    read: impl FnOnce(&dyn ByteSource, Span, KeyEncoding) -> Result<T, ValidationIssue>,
) -> Result<T, ValidationIssue> {
    let _floor = memory.reserve(2048)?;
    let source = CacheKeySource {
        root: held.root,
        key,
        backup: held.backup,
        stamp,
    };
    let logical =
        super::super::super::cache::decoded::Decoded::replay(&source, memory, held.cancel)?;
    if span.start >= span.end
        || span.end > logical_len.unwrap_or(stamp.len())
        || logical.as_ref().map(ByteSource::len) != logical_len
    {
        return Err(ValidationIssue::InvalidSpan);
    }
    match logical {
        Some(decoded) => decoded.checked(read(&decoded, span, KeyEncoding::JsonDecoded)),
        None => read(&source, span, KeyEncoding::JsonDecoded),
    }
}
