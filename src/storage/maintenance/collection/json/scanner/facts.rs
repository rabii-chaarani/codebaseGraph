use super::{JsonFailure, JsonToken, MaintenanceJsonReader, Read};
use sha2::Digest;

impl<R: Read> MaintenanceJsonReader<R> {
    pub(crate) fn next_token(&mut self) -> Result<Option<JsonToken>, JsonFailure> {
        if self.failed {
            return Err(JsonFailure::Malformed);
        }
        let result = self.next_inner();
        if result.is_err() {
            self.failed = true;
        }
        result
    }
    /// Logical consumed offset, excluding buffered read-ahead. Facts only.
    pub(crate) fn position(&self) -> u64 {
        self.offset
    }
    /// Available only after complete EOF validation. Compact means whitespace
    /// removal, NOT schema-specific or Serde canonicalization.
    pub(crate) fn finish(mut self) -> Result<([u8; 32], [u8; 32]), JsonFailure> {
        while self.next_token()?.is_some() {}
        Ok((
            self.raw_hash.finalize().into(),
            self.compact_hash.finalize().into(),
        ))
    }
}
