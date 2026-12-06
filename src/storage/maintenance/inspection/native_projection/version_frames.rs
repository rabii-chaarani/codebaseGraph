use super::{ByteSource, CatalogCursor, NativeUnknown};

mod deletion;
mod entry;

impl<S: ByteSource + ?Sized> CatalogCursor<'_, S> {
    pub(super) fn versions(&mut self) -> Result<(), NativeUnknown> {
        if !self.flag()? {
            return Ok(());
        }
        let count = self.u64()?;
        for _ in 0..count {
            if self.flag()? {
                entry::read(self)?;
            }
        }
        // Missing trailing entries are implicitly inserted and retained.
        Ok(())
    }
}
