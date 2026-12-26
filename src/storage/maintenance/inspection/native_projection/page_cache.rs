use super::page_io::read_exact_at;
use super::{ByteSource, NativeUnknown, PAGE_BYTES};

pub(super) struct NativeDataScratch {
    page: [u8; PAGE_BYTES as usize],
    tag: Option<u32>,
}

impl NativeDataScratch {
    pub(super) fn new() -> Self {
        Self {
            page: [0; PAGE_BYTES as usize],
            tag: None,
        }
    }

    pub(super) fn read<S: ByteSource + ?Sized>(
        &mut self,
        source: &S,
        page: u32,
        offset: usize,
        out: &mut [u8],
    ) -> Result<(), NativeUnknown> {
        // Validate the window before reading a new page. An invalid request
        // leaves the previously cached page available.
        let end = offset
            .checked_add(out.len())
            .filter(|&end| end <= self.page.len())
            .ok_or(NativeUnknown::InvalidRange)?;
        if self.tag != Some(page) {
            // A failed fill may have overwritten part of the buffer. Publish
            // the replacement tag only after the entire page is available.
            self.tag = None;
            let base = u64::from(page)
                .checked_mul(PAGE_BYTES)
                .ok_or(NativeUnknown::Overflow)?;
            read_exact_at(source, base, &mut self.page)?;
            self.tag = Some(page);
        }
        out.copy_from_slice(&self.page[offset..end]);
        Ok(())
    }
}
