use crate::storage::locks::FixedControlError;
use crate::storage::maintenance_legacy_stream::source::{
    ActiveSourceSnapshot, LegacyClosedVersion, StreamSource,
};

impl StreamSource {
    pub(in crate::storage::maintenance_legacy_stream) fn encode(&self, out: &mut [u8; 512]) {
        match self {
            Self::Closed(s) => s.encode_checkpoint(out),
            Self::Active(s) => s.encode(out),
        }
    }
    pub(in crate::storage::maintenance_legacy_stream) fn decode(
        b: &[u8; 512],
    ) -> Result<Self, FixedControlError> {
        if &b[..8] == b"CGLGAS01" {
            Ok(Self::Active(ActiveSourceSnapshot::decode(b)?))
        } else {
            Ok(Self::Closed(LegacyClosedVersion::decode_checkpoint(b)?))
        }
    }
}
