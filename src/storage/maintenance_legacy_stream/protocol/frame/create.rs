mod image;

use crate::storage::locks::FixedControlError;
use crate::storage::maintenance_budget::CleanupMemory;
use crate::storage::maintenance_legacy_stream::protocol::frame::{
    geometry::length, kind::LegacyFrameKind, record::LegacyStreamFrame, storage::reserve,
};

impl LegacyStreamFrame {
    pub(crate) fn new(
        kind: LegacyFrameKind,
        context: [u8; 32],
        sequence: u64,
        previous: [u8; 32],
        payload: &[u8],
        memory: &CleanupMemory,
    ) -> Result<Self, FixedControlError> {
        let _floor = memory.reserve(8192).map_err(FixedControlError::Resource)?;
        let len = length(payload.len())?;
        kind.validate(payload)?;
        let mut bytes = reserve(memory, len)?;
        let digest = image::encode(
            bytes.as_mut_slice(),
            kind.byte(),
            context,
            sequence,
            previous,
            payload,
        );
        Ok(Self {
            bytes,
            kind,
            sequence,
            context,
            previous,
            digest,
        })
    }
}
