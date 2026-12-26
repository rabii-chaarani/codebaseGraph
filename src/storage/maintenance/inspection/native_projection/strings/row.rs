use super::super::{ByteSource, NativeDataScratch, ValidationIssue};
use super::{read, NativeStringLocator};
use std::cell::RefCell;

/// A logical string view that borrows the selected-row scan's charged cache.
pub(in super::super) struct RowStringSource<'a, 'b, S: ByteSource + ?Sized> {
    pub(in super::super) source: &'a S,
    pub(in super::super) locator: NativeStringLocator,
    pub(in super::super) scratch: &'b RefCell<NativeDataScratch>,
}

impl<S: ByteSource + ?Sized> ByteSource for RowStringSource<'_, '_, S> {
    fn len(&self) -> u64 {
        self.locator.length
    }

    fn read_at(&self, offset: u64, out: &mut [u8]) -> Result<usize, ValidationIssue> {
        // Reuse the scan's cache while validating the row's text. Each
        // logical field can be streamed without reserving a separate page.
        read::locator_bytes(self.source, self.locator, self.scratch, offset, out)
    }
}
