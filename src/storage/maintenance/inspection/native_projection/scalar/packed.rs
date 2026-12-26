use super::{ByteSource, NativeDataScratch, NativeUnknown};

mod position;

pub(super) struct Position {
    page: u32,
    bit: u64,
    width: u32,
}

impl Position {
    pub(super) fn read<S: ByteSource + ?Sized>(
        self,
        source: &S,
        scratch: &mut NativeDataScratch,
        offset: u64,
    ) -> Result<u64, NativeUnknown> {
        // Pack positions restart on every page. Read the bytes that cover the
        // value's shift and width within this page.
        let shift = (self.bit % 8) as u32;
        let count = ((shift + self.width).div_ceil(8)) as usize;
        // An unaligned scalar can span nine bytes. Decode a zero-padded
        // little-endian word before applying the frame offset.
        let mut encoded = [0u8; 16];
        scratch.read(
            source,
            self.page,
            (self.bit / 8) as usize,
            &mut encoded[..count],
        )?;
        let mask = (1u128 << self.width) - 1;
        let value = (u128::from_le_bytes(encoded) >> shift) & mask;
        u64::try_from(value)
            .map_err(|_| NativeUnknown::Overflow)?
            .checked_add(offset)
            .ok_or(NativeUnknown::Overflow)
    }
}
