mod image;

use crate::storage::locks::FixedControlError;
use crate::storage::maintenance::collection::budget::CleanupMemory;
use {
    crate::storage::maintenance::legacy::stream::protocol::frame::geometry::length,
    crate::storage::maintenance::legacy::stream::protocol::frame::kind::LegacyFrameKind,
    crate::storage::maintenance::legacy::stream::protocol::frame::record::LegacyStreamFrame,
    crate::storage::maintenance::legacy::stream::protocol::frame::storage::reserve,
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
        let mut bytes = reserve(memory, len, std::mem::size_of::<Self>())?;
        let link = image::encode(
            bytes.as_mut_slice(),
            kind.byte(),
            context,
            sequence,
            previous,
            payload,
        );
        Ok(Self { bytes, kind, link })
    }
}
