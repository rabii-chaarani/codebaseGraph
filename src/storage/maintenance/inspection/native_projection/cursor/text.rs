use super::super::CleanupMemory;
use super::{ByteSource, CatalogCursor, NativeUnknown};
use {
    crate::storage::maintenance::inspection::validation::key_stream_hash,
    crate::storage::maintenance::inspection::validation::KeyEncoding,
    crate::storage::maintenance::inspection::validation::Span,
};

impl<S: ByteSource + ?Sized> CatalogCursor<'_, S> {
    pub(in super::super) fn text(&mut self, memory: &CleanupMemory) -> Result<Span, NativeUnknown> {
        let len = self.u64()?;
        let span = Span {
            start: self.at,
            end: self.at.checked_add(len).ok_or(NativeUnknown::Overflow)?,
        };
        if span.end > self.end {
            return Err(NativeUnknown::Truncated);
        }
        key_stream_hash(self.source, span, KeyEncoding::NativeUtf8, 0, memory)?;
        self.skip(len)?;
        Ok(span)
    }
}
