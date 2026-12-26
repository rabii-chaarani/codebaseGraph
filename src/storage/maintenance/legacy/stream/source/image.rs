use crate::storage::locks::FixedControlError;
use {
    crate::storage::maintenance::legacy::stream::source::ActiveSourceSnapshot,
    crate::storage::maintenance::legacy::stream::source::LegacyClosedVersion,
    crate::storage::maintenance::legacy::stream::source::StreamSource,
};

impl StreamSource {
    pub(in crate::storage::maintenance::legacy::stream) fn encode(&self, out: &mut [u8; 512]) {
        match self {
            Self::Closed(s) => s.encode_checkpoint(out),
            Self::Active(s) => s.encode(out),
        }
    }
    pub(in crate::storage::maintenance::legacy::stream) fn decode(
        b: &[u8; 512],
    ) -> Result<Self, FixedControlError> {
        if &b[..8] == b"CGLGAS01" {
            Ok(Self::Active(ActiveSourceSnapshot::decode(b)?))
        } else {
            Ok(Self::Closed(LegacyClosedVersion::decode_checkpoint(b)?))
        }
    }
}
