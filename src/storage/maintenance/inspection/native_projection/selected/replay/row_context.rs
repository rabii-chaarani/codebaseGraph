use super::super::super::NativeHeader43Facts;
use super::super::super::{NativeDataScratch, RowStringSource};
use super::{ByteSource, CleanupMemory};
use crate::storage::maintenance::inspection::native_projection::NativeStringLocator;
use std::cell::RefCell;

pub(super) struct RowContext<'a, S: ByteSource + ?Sized> {
    pub(super) source: &'a S,
    pub(super) memory: &'a CleanupMemory,
    pub(super) header: NativeHeader43Facts,
    pub(super) scratch: RefCell<NativeDataScratch>,
}

impl<'a, S: ByteSource + ?Sized> RowContext<'a, S> {
    pub(super) fn new(
        source: &'a S,
        memory: &'a CleanupMemory,
        header: NativeHeader43Facts,
    ) -> Self {
        // Column cursors and logical string views reuse the same cache
        // reserved for this pass.
        Self {
            source,
            memory,
            header,
            scratch: RefCell::new(NativeDataScratch::new()),
        }
    }

    pub(super) fn logical(&self, locator: NativeStringLocator) -> RowStringSource<'_, '_, S> {
        RowStringSource {
            source: self.source,
            locator,
            scratch: &self.scratch,
        }
    }
}
