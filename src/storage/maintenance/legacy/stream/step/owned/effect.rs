mod apply;

use crate::storage::maintenance::collection::budget::ReservedBytes;

pub(in super::super) enum StreamEffect {
    None,
    Append { offset: u64, wire: ReservedBytes },
    Reset { offset: u64 },
}

impl StreamEffect {
    pub(in super::super) fn count(&self) -> usize {
        match self {
            Self::None => 0,
            Self::Append { .. } => 3,
            Self::Reset { .. } => 2,
        }
    }
}
