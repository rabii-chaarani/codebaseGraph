use super::super::super::{NativeDataScratch, NativeHeader43Facts, NativeStringLocator};
use super::super::segment::check_selected_segment_ranges;
use super::{ByteSource, ColumnCursor, NativeUnknown};

mod locator;

impl<S: ByteSource + ?Sized> ColumnCursor<'_, S> {
    pub(in super::super::super) fn value(
        &mut self,
        row: u64,
        header: NativeHeader43Facts,
        scratch: &mut NativeDataScratch,
    ) -> Result<Option<NativeStringLocator>, NativeUnknown> {
        let segment = self.segment_at(row, u64::from(header.data_file_pages))?;
        check_selected_segment_ranges(segment, header)?;
        let ordinal = row
            .checked_sub(self.start_row)
            .ok_or(NativeUnknown::InvalidRange)?;
        locator::read(&self.reader, scratch, segment, ordinal)
    }
}
