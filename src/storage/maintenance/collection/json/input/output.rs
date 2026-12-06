use sha2::Digest;

use std::io::Read;
use {
    crate::storage::maintenance::collection::json::JsonFailure,
    crate::storage::maintenance::collection::json::MaintenanceJsonReader,
};

impl<R: Read> MaintenanceJsonReader<R> {
    pub(in crate::storage::maintenance::collection::json) fn byte(
        &mut self,
        compact: bool,
    ) -> Result<u8, JsonFailure> {
        let byte = self.peek()?.ok_or(JsonFailure::Malformed)?;
        self.offset = self
            .offset
            .checked_add(1)
            .ok_or(JsonFailure::OffsetOverflow)?;
        self.cursor += 1;
        self.raw_hash.update([byte]);
        if compact {
            self.compact_hash.update([byte]);
        }
        Ok(byte)
    }
}
