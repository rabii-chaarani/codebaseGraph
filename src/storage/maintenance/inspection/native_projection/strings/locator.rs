use super::super::{NativePrimitiveMetadata, NativeUnknown};

/// A selected dictionary DATA span that can be read independently of its group.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct NativeStringLocator {
    pub(in super::super) source: u8,
    pub(in super::super) compression: u8,
    pub(in super::super) bits: u8,
    pub(in super::super) reserved: [u8; 5],
    pub(in super::super) page: u32,
    pub(in super::super) pages: u32,
    pub(in super::super) values: u64,
    pub(in super::super) min: u64,
    pub(in super::super) max: u64,
    pub(crate) start: u64,
    pub(crate) length: u64,
}
const _: [(); 56] = [(); std::mem::size_of::<NativeStringLocator>()];

impl NativeStringLocator {
    pub(super) fn metadata(self) -> NativePrimitiveMetadata {
        // String locators keep only the scalar byte extrema. Restore the
        // zero-extended fields expected by the native scalar reader.
        let mut min = [0; 16];
        let mut max = [0; 16];
        min[..8].copy_from_slice(&self.min.to_le_bytes());
        max[..8].copy_from_slice(&self.max.to_le_bytes());
        NativePrimitiveMetadata {
            page: self.page,
            pages: self.pages,
            values: self.values,
            min,
            max,
            compression: self.compression,
        }
    }
}

pub(super) fn validate(locator: NativeStringLocator) -> Result<(), NativeUnknown> {
    if locator.source != 0
        || locator.bits != 8
        || locator.reserved != [0; 5]
        || locator
            .start
            .checked_add(locator.length)
            .is_none_or(|end| end > locator.values)
    {
        return Err(NativeUnknown::InvalidRange);
    }
    Ok(())
}
