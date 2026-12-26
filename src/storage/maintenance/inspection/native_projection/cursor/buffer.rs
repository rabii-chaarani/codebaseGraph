use super::{ByteSource, CatalogCursor, NativeUnknown};

impl<S: ByteSource + ?Sized> CatalogCursor<'_, S> {
    pub(in super::super) fn byte(&mut self) -> Result<u8, NativeUnknown> {
        if self.at >= self.end {
            return Err(NativeUnknown::Truncated);
        }
        if self.index == self.filled {
            self.refill()?;
        }
        let byte = self.bytes[self.index];
        self.index += 1;
        self.at += 1;
        Ok(byte)
    }

    fn refill(&mut self) -> Result<(), NativeUnknown> {
        let count = (self.end - self.at).min(self.bytes.len() as u64) as usize;
        self.filled = self.source.read_at(self.at, &mut self.bytes[..count])?;
        self.index = 0;
        if !(1..=count).contains(&self.filled) {
            return Err(NativeUnknown::Truncated);
        }
        Ok(())
    }

    pub(in super::super) fn skip(&mut self, count: u64) -> Result<(), NativeUnknown> {
        self.at = self.at.checked_add(count).ok_or(NativeUnknown::Overflow)?;
        if self.at > self.end {
            return Err(NativeUnknown::Truncated);
        }
        self.index = 0;
        self.filled = 0;
        Ok(())
    }
}
