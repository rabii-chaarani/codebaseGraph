mod payload;

use crate::storage::maintenance_budget::ReservedBytes;
use crate::storage::maintenance_legacy_stream::protocol::frame::kind::LegacyFrameKind;

pub(crate) struct LegacyStreamFrame {
    pub(in crate::storage::maintenance_legacy_stream) bytes: ReservedBytes,
    pub(in crate::storage::maintenance_legacy_stream) kind: LegacyFrameKind,
    pub(in crate::storage::maintenance_legacy_stream) sequence: u64,
    pub(in crate::storage::maintenance_legacy_stream) context: [u8; 32],
    pub(in crate::storage::maintenance_legacy_stream) previous: [u8; 32],
    pub(in crate::storage::maintenance_legacy_stream) digest: [u8; 32],
}
