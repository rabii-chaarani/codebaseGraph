use super::{ByteSource, CatalogCursor, NativeUnknown};

impl<S: ByteSource + ?Sized> CatalogCursor<'_, S> {
    pub(in super::super) fn array<const N: usize>(&mut self) -> Result<[u8; N], NativeUnknown> {
        let mut bytes = [0; N];
        for byte in &mut bytes {
            *byte = self.byte()?;
        }
        Ok(bytes)
    }

    pub(in super::super) fn u32(&mut self) -> Result<u32, NativeUnknown> {
        Ok(u32::from_le_bytes(self.array()?))
    }

    pub(in super::super) fn u64(&mut self) -> Result<u64, NativeUnknown> {
        Ok(u64::from_le_bytes(self.array()?))
    }
}
