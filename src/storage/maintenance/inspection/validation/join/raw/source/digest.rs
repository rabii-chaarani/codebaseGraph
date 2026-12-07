use crate::storage::maintenance::inspection::validation::{Decoded, JoinEvent, ValidationIssue};

use super::{Input, ReplayEvents};
use sha2::{Digest, Sha256};

impl<S: ReplayEvents + ?Sized> Input<'_, S> {
    pub(in super::super) fn hash(&self, event: JoinEvent) -> Result<[u8; 32], ValidationIssue> {
        if self.forced {
            return Ok([0; 32]);
        }
        let mut hash = Sha256::new();
        hash.update(event.domain.to_le_bytes());
        let mut decoded = Decoded::new(self.source, event.id)?;
        while let Some(byte) = decoded.next()? {
            hash.update([byte]);
        }
        Ok(hash.finalize().into())
    }
}
