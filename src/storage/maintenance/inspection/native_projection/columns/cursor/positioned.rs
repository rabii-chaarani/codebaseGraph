use super::{ByteSource, ColumnCursor, NativeUnknown, StringSegment};

impl<S: ByteSource + ?Sized> ColumnCursor<'_, S> {
    pub(super) fn segment_at(
        &mut self,
        row: u64,
        available: u64,
    ) -> Result<StringSegment, NativeUnknown> {
        while self.current.is_none() || row >= self.end_row {
            if self.remaining == 0 {
                return Err(self.reader.fail(114));
            }
            let segment = self.reader.string_segment(available)?;
            self.current = Some(segment);
            self.remaining -= 1;
            self.start_row = self.end_row;
            self.end_row = self
                .end_row
                .checked_add(segment.parent.values)
                .ok_or(NativeUnknown::Overflow)?;
        }
        Ok(self.current.unwrap())
    }
}
