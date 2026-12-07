pub(super) mod frame;
pub(in crate::storage::maintenance) mod header;
pub(in crate::storage::maintenance::legacy::stream) mod position;
pub(in crate::storage::maintenance::legacy::stream) mod state;
pub(super) mod wire;

pub(crate) use frame::{kind::LegacyFrameKind, record::LegacyStreamFrame};
pub(crate) use header::{
    geometry::CURSOR_BYTES, kind::LegacyStreamKind, record::LegacyStreamHeader,
};
