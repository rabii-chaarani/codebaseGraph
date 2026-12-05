use crate::storage::maintenance_legacy_stream::protocol::frame::kind::LegacyFrameKind;

#[derive(Clone, Copy)]
pub(in crate::storage::maintenance_legacy_stream) struct FramePayload<'a> {
    pub(in crate::storage::maintenance_legacy_stream) kind: LegacyFrameKind,
    pub(in crate::storage::maintenance_legacy_stream) bytes: &'a [u8],
}
