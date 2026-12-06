use super::{ByteSource, NativeUnknown, VersionCursor};

impl<S: ByteSource + ?Sized> VersionCursor<'_, S> {
    pub(super) fn read_vector(&mut self, index: u64) -> Result<(), NativeUnknown> {
        self.insert = true;
        self.deletion = 0;
        self.same = 0;
        if index >= self.vectors || !self.reader.flag()? {
            return Ok(());
        }
        self.insert = self.reader.byte()? == 2;
        self.deletion = self.reader.byte()?;
        if self.deletion == 1 {
            self.same = self.reader.u64()?;
        }
        Ok(())
    }
}
