use super::{ByteSource, NativeUnknown, VersionCursor};

impl<S: ByteSource + ?Sized> VersionCursor<'_, S> {
    pub(in super::super) fn visible(&mut self, row: u64) -> Result<bool, NativeUnknown> {
        if row % 2048 == 0 {
            self.read_vector(row / 2048)?;
        }
        let deleted = if self.deletion == 0 {
            false
        } else if self.same == u64::MAX {
            self.reader.u64()? != u64::MAX
        } else {
            true
        };
        Ok(self.insert && !deleted)
    }
}
