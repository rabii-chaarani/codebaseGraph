mod start;

pub(super) use start::InitialStream;

use crate::storage::maintenance_budget::MemoryBox;
use crate::storage::maintenance_legacy_stream::protocol::frame::record::LegacyStreamFrame;

pub(crate) enum LegacyStreamAction {
    Start(MemoryBox<InitialStream>),
    BeginAppend(LegacyStreamFrame),
    FinishAppend(LegacyStreamFrame),
    Done,
    BeginReset,
    FinishReset,
}
