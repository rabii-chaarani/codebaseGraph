mod address;
mod geometry;
mod positions;
mod relationships;

use crate::storage::locks::FixedControlError;
use crate::storage::maintenance_legacy_stream::protocol::header::record::LegacyStreamHeader;

impl LegacyStreamHeader {
    pub(crate) fn decode(bytes: &[u8]) -> Result<Self, FixedControlError> {
        geometry::check(bytes)?;
        let (identity, intent) = address::read(bytes)?;
        let header = Self {
            cursor: bytes[16..1121].try_into().unwrap(),
            identity,
            intent,
            extent: positions::read(bytes),
            checkpoint: positions::checkpoint(bytes),
        };
        relationships::check(header.extent, header.checkpoint, header.intent)?;
        Ok(header)
    }
}
