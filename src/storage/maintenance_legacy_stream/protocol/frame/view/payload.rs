use crate::storage::maintenance_legacy_stream::protocol::frame::fingerprint::FrameFingerprint;
use crate::storage::maintenance_legacy_stream::protocol::frame::kind::LegacyFrameKind;

#[derive(Clone, Copy)]
pub(in crate::storage::maintenance_legacy_stream) struct FramePayload<'a> {
    pub(in crate::storage::maintenance_legacy_stream) kind: LegacyFrameKind,
    pub(in crate::storage::maintenance_legacy_stream) bytes: &'a [u8],
}

pub(in crate::storage::maintenance_legacy_stream) fn checked(
    tag: u8,
    bytes: &[u8],
) -> Result<FramePayload<'_>, FixedControlError> {
    let kind = LegacyFrameKind::parse(tag)?;
    kind.validate(bytes)?;
    Ok(FramePayload { kind, bytes })
}

impl FramePayload<'_> {
    pub(in crate::storage::maintenance_legacy_stream) fn fingerprint(
        self,
        len: u64,
        digest: [u8; 32],
    ) -> FrameFingerprint {
        FrameFingerprint {
            kind: self.kind,
            len,
            digest,
        }
    }
}
use crate::storage::locks::FixedControlError;
