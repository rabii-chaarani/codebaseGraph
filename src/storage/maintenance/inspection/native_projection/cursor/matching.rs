use super::super::page_io::read_exact_at;
use super::{ByteSource, CatalogCursor, NativeUnknown};
use crate::storage::maintenance::inspection::validation::Span;

mod concat;

impl<S: ByteSource + ?Sized> CatalogCursor<'_, S> {
    pub(in super::super) fn matches(&self, span: Span, text: &[u8]) -> Result<bool, NativeUnknown> {
        if span.end - span.start != text.len() as u64 {
            return Ok(false);
        }
        for (index, expected) in text.iter().enumerate() {
            let mut actual = [0];
            read_exact_at(self.source, span.start + index as u64, &mut actual)?;
            if actual[0] != *expected {
                return Ok(false);
            }
        }
        Ok(true)
    }
}
