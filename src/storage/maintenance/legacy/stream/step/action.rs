mod start;

pub(super) use start::InitialStream;

use crate::storage::maintenance::collection::budget::MemoryBox;
use crate::storage::maintenance::legacy::stream::protocol::frame::record::LegacyStreamFrame;

pub(crate) enum LegacyStreamAction {
    Start(MemoryBox<InitialStream>),
    BeginAppend(LegacyStreamFrame),
    FinishAppend(LegacyStreamFrame),
    Done,
    BeginReset,
    FinishReset,
}
