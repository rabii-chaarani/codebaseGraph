use super::super::super::{NativePrimitiveMetadata, NativeUnknown, INVALID_PAGE, PAGE_BYTES};
use super::Position;

impl Position {
    pub(in crate::storage::maintenance::inspection::native_projection::scalar) fn new(
        metadata: NativePrimitiveMetadata,
        bits: u8,
        width: u32,
        ordinal: u64,
    ) -> Result<Self, NativeUnknown> {
        // Equal-value producer chunks use CONSTANT.
        if !(1..=u32::from(bits)).contains(&width)
            || matches!(metadata.page, 0 | INVALID_PAGE)
            || metadata.pages == 0
        {
            return Err(NativeUnknown::InvalidRange);
        }
        let per_page = PAGE_BYTES * 8 / u64::from(width);
        let page_index = ordinal / per_page;
        if page_index >= u64::from(metadata.pages) {
            return Err(NativeUnknown::InvalidRange);
        }
        let page = metadata
            .page
            .checked_add(u32::try_from(page_index).map_err(|_| NativeUnknown::Overflow)?)
            .ok_or(NativeUnknown::Overflow)?;
        let bit = (ordinal % per_page) * u64::from(width);
        Ok(Self { page, bit, width })
    }
}
