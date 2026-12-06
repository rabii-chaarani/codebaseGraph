use super::super::{ByteSource, CleanupMemory, NativeDataScratch, NativeUnknown, ValidationIssue};
use super::{locator, read, NativeStringLocator};
use crate::storage::maintenance::collection::budget::MemoryReservation;
use std::cell::RefCell;

/// A logical UTF-8 source with a DATA cache charged to the caller's account.
pub(crate) struct NativeStringSource<'a, S: ByteSource + ?Sized> {
    source: &'a S,
    locator: NativeStringLocator,
    scratch: RefCell<NativeDataScratch>,
    _floor: MemoryReservation,
}

impl<'a, S: ByteSource + ?Sized> NativeStringSource<'a, S> {
    pub(crate) fn new(
        source: &'a S,
        locator: NativeStringLocator,
        memory: &CleanupMemory,
    ) -> Result<Self, NativeUnknown> {
        locator::validate(locator)?;
        // Hold the charge for the locator and its independent cache for the
        // lifetime of this view into the caller's immutable source.
        let floor = memory
            .reserve(std::mem::size_of::<Self>())
            .map_err(ValidationIssue::from)?;
        Ok(Self {
            source,
            locator,
            scratch: RefCell::new(NativeDataScratch::new()),
            _floor: floor,
        })
    }
}

impl<S: ByteSource + ?Sized> ByteSource for NativeStringSource<'_, S> {
    fn len(&self) -> u64 {
        self.locator.length
    }

    fn read_at(&self, offset: u64, out: &mut [u8]) -> Result<usize, ValidationIssue> {
        read::locator_bytes(self.source, self.locator, &self.scratch, offset, out)
    }
}
