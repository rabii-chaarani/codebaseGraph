use crate::storage::locks::{FixedControlError, FixedControlProblem};
use crate::storage::maintenance::{MaintenanceCursor, CURSOR_BYTES};
use {
    crate::storage::maintenance::lifecycle::admission::PreparedPrivateMetadata,
    crate::storage::maintenance::lifecycle::admission::RootOriginBinding,
};

use super::format::MAGIC;
use super::Control;

mod generation;
mod header;

const CONTROL_BYTES: usize = 224 + CURSOR_BYTES;

impl Control {
    pub(in crate::storage::maintenance::collection::generation_engine) fn encode(
        &self,
    ) -> [u8; CONTROL_BYTES] {
        let mut b = [0; CONTROL_BYTES];
        b[..8].copy_from_slice(MAGIC);
        b[8] = self.stage;
        b[9] = self.selected;
        b[10] = self.generation_len;
        b[16..24].copy_from_slice(&self.source_epoch.to_le_bytes());
        b[24..56].copy_from_slice(&self.operation);
        b[56..88].copy_from_slice(&self.proof_digest);
        b[88..216].copy_from_slice(&self.generation);
        b[224..].copy_from_slice(&self.cursor.encode());
        b
    }

    pub(in crate::storage::maintenance::collection::generation_engine) fn read(
        metadata: &PreparedPrivateMetadata,
        scope: RootOriginBinding,
    ) -> Result<Self, FixedControlError> {
        Self::decode(metadata.payload().ok_or_else(invalid_wire)?, scope)
    }

    pub(in crate::storage::maintenance::collection::generation_engine) fn decode(
        b: &[u8],
        scope: RootOriginBinding,
    ) -> Result<Self, FixedControlError> {
        header::validate(b)?;
        let generation = generation::decode(b)?;
        Ok(Self {
            stage: b[8],
            selected: b[9],
            generation_len: b[10],
            source_epoch: u64::from_le_bytes(b[16..24].try_into().unwrap()),
            operation: b[24..56].try_into().unwrap(),
            proof_digest: b[56..88].try_into().unwrap(),
            generation,
            cursor: MaintenanceCursor::decode(b[224..].try_into().unwrap(), scope.incarnation)
                .map_err(|_| invalid_wire())?,
        })
    }
}

fn invalid_wire() -> FixedControlError {
    FixedControlError::Invalid(FixedControlProblem::Changed)
}
