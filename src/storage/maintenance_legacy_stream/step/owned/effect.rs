mod apply;

use crate::storage::maintenance_budget::ReservedBytes;

pub(in crate::storage::maintenance_legacy_stream::step) enum StreamEffect {
    None,
    Append { offset: u64, wire: ReservedBytes },
    Reset { offset: u64 },
}

impl StreamEffect {
    pub(in crate::storage::maintenance_legacy_stream::step) fn count(&self) -> usize {
        match self {
            Self::None => 0,
            Self::Append { .. } => 3,
            Self::Reset { .. } => 2,
        }
    }
}
