use super::DecodedString;
use crate::storage::maintenance::collection::json::JsonFailure;
use sha2::{Digest, Sha256};

impl DecodedString {
    pub(in crate::storage::maintenance::collection::json::string) fn new() -> Self {
        Self {
            hash: Sha256::new(),
            len: 0,
            producer_escapes: true,
        }
    }

    pub(in crate::storage::maintenance::collection::json::string) fn add(
        &mut self,
        bytes: &[u8],
        producer_escapes: bool,
    ) -> Result<(), JsonFailure> {
        self.len = self
            .len
            .checked_add(bytes.len() as u64)
            .ok_or(JsonFailure::OffsetOverflow)?;
        self.hash.update(bytes);
        self.producer_escapes &= producer_escapes;
        Ok(())
    }
}
