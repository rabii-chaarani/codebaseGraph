use super::super::{CleanupMemory, NativeDefaultFacts};
use super::{ByteSource, CatalogCursor, NativeUnknown};

mod expression;
mod null;
mod value;

impl<S: ByteSource + ?Sized> CatalogCursor<'_, S> {
    pub(in super::super) fn literal(
        &mut self,
        memory: &CleanupMemory,
        expected: (u8, u8),
    ) -> Result<NativeDefaultFacts, NativeUnknown> {
        let raw = expression::read(self, memory)?;
        let (datatype, is_null) = value::read(self)?;
        if is_null {
            null::consume(self, memory, raw, datatype, expected)?;
            return Ok(NativeDefaultFacts::Null);
        }
        if datatype == (50, 20) && expected == (50, 20) {
            Ok(NativeDefaultFacts::Text(self.text(memory)?))
        } else {
            Err(self.fail(74))
        }
    }
}
