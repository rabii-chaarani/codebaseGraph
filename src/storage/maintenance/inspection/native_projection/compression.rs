use super::{
    check_range, ByteSource, CatalogCursor, NativePageRange, NativePrimitiveMetadata, NativeUnknown,
};

mod alp;
mod fields;

impl<S: ByteSource + ?Sized> CatalogCursor<'_, S> {
    pub(super) fn compression_metadata(
        &mut self,
        available: u64,
        allow_alp: bool,
    ) -> Result<NativePrimitiveMetadata, NativeUnknown> {
        let metadata = fields::read(self)?;
        if metadata.compression > 4 || (!allow_alp && metadata.compression == 4) {
            return Err(self.fail(90));
        }
        // Constant and parent-string chunks can have no physical DATA pages.
        // Scalar readers validate their own width and page requirements.
        if metadata.pages != 0 {
            check_range(
                NativePageRange {
                    start: metadata.page,
                    count: metadata.pages,
                },
                available,
            )?;
        }
        if metadata.compression == 4 {
            alp::read(self)?;
        }
        Ok(metadata)
    }
}
