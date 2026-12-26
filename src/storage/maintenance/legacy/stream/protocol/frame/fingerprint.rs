use super::kind::LegacyFrameKind;
use crate::storage::locks::FixedControlError;

/// The exact frame promised by a durable append intent.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(in crate::storage::maintenance::legacy::stream) struct FrameFingerprint {
    pub(in crate::storage::maintenance::legacy::stream) kind: LegacyFrameKind,
    pub(in crate::storage::maintenance::legacy::stream) len: u64,
    pub(in crate::storage::maintenance::legacy::stream) digest: [u8; 32],
}

pub(in crate::storage::maintenance::legacy::stream) fn decode(
    kind: u8,
    len: u64,
    digest: [u8; 32],
) -> Result<FrameFingerprint, FixedControlError> {
    Ok(FrameFingerprint {
        kind: LegacyFrameKind::parse(kind)?,
        len,
        digest,
    })
}

pub(in crate::storage::maintenance::legacy::stream) fn before_append() -> FrameFingerprint {
    FrameFingerprint {
        kind: LegacyFrameKind::CacheCertificate,
        len: 0,
        digest: [0; 32],
    }
}

pub(in crate::storage::maintenance::legacy::stream) fn after_association() -> FrameFingerprint {
    FrameFingerprint {
        kind: LegacyFrameKind::AssociationCheckpoint,
        len: 0,
        digest: [0; 32],
    }
}

pub(in crate::storage::maintenance::legacy::stream) fn association_kind(
    pending: Option<FrameFingerprint>,
    awaiting: bool,
) -> LegacyFrameKind {
    pending.map(|frame| frame.kind).unwrap_or(if awaiting {
        LegacyFrameKind::AssociationCheckpoint
    } else {
        LegacyFrameKind::CacheCertificate
    })
}
