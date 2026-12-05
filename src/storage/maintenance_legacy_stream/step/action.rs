mod start;

pub(super) use start::InitialStream;

use crate::storage::maintenance_legacy_stream::protocol::frame::record::LegacyStreamFrame;

pub(crate) enum LegacyStreamAction {
    Start(InitialStream),
    BeginAppend(LegacyStreamFrame),
    FinishAppend(LegacyStreamFrame),
    Done,
    BeginReset,
    FinishReset,
}
