use super::super::page_io::read_exact_at;
use super::super::{ByteSource, CleanupMemory, NativeUnknown};
use {
    crate::storage::maintenance::inspection::validation::key_stream_hash,
    crate::storage::maintenance::inspection::validation::KeyEncoding,
    crate::storage::maintenance::inspection::validation::Span,
};

pub(in super::super) fn validate_logical_utf8(
    source: &impl ByteSource,
    memory: &CleanupMemory,
) -> Result<(), NativeUnknown> {
    let span = Span {
        start: 0,
        end: source.len(),
    };
    key_stream_hash(source, span, KeyEncoding::NativeUtf8, 0, memory)?;
    Ok(())
}

pub(in super::super) fn logical_matches(
    source: &impl ByteSource,
    text: &[u8],
) -> Result<bool, NativeUnknown> {
    if source.len() != text.len() as u64 {
        return Ok(false);
    }
    let mut actual = [0];
    for (index, expected) in text.iter().enumerate() {
        read_exact_at(source, index as u64, &mut actual)?;
        if actual[0] != *expected {
            return Ok(false);
        }
    }
    Ok(true)
}
