use super::{ByteSource, CatalogCursor, NativePrimitiveMetadata, NativeUnknown};

mod descriptor;
mod dictionary;

impl<S: ByteSource + ?Sized> CatalogCursor<'_, S> {
    pub(super) fn chunk_data(
        &mut self,
        available: u64,
    ) -> Result<(u8, u8, NativePrimitiveMetadata), NativeUnknown> {
        let (logical, physical, metadata) = descriptor::read(self, available)?;
        if matches!(physical, 20 | 21) {
            dictionary::read(self, available, metadata.values)?;
        }
        Ok((logical, physical, metadata))
    }
}
