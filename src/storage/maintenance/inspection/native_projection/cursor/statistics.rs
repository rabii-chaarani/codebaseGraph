use super::{ByteSource, CatalogCursor, NativeUnknown};

impl<S: ByteSource + ?Sized> CatalogCursor<'_, S> {
    pub(in super::super) fn skip_table_statistics(&mut self) -> Result<(), NativeUnknown> {
        let _cardinality = self.u64()?;
        let count = self.u64()?;
        for _ in 0..count {
            if self.flag()? {
                self.skip(64)?;
            }
        }
        Ok(())
    }
}
