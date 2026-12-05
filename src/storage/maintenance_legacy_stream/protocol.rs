pub(super) mod frame;
pub(super) mod header;
pub(in crate::storage::maintenance_legacy_stream) mod position;
pub(super) mod wire;

pub(crate) use frame::{kind::LegacyFrameKind, record::LegacyStreamFrame};
pub(crate) use header::{
    geometry::CURSOR_BYTES, kind::LegacyStreamKind, record::LegacyStreamHeader,
};
