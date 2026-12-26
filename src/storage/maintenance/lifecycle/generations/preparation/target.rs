use crate::storage::maintenance::lifecycle::admission::PreparedTargetBinding;
use std::path::PathBuf;
use {
    crate::storage::maintenance::collection::budget::MemoryBox,
    crate::storage::maintenance::collection::budget::MemoryReservation,
};

pub(in crate::storage::maintenance::lifecycle::generations) struct Preparation {
    pub(in crate::storage::maintenance::lifecycle::generations) storage: PathBuf,
    pub(in crate::storage::maintenance::lifecycle::generations) artifacts: PathBuf,
    pub(in crate::storage::maintenance::lifecycle::generations) binding:
        MemoryBox<PreparedTargetBinding>,
    pub(in crate::storage::maintenance::lifecycle::generations) floor: MemoryReservation,
}
