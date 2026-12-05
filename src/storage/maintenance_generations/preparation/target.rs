use crate::storage::maintenance_admission::PreparedTargetBinding;
use crate::storage::maintenance_budget::{MemoryBox, MemoryReservation};
use std::path::PathBuf;

pub(in crate::storage::maintenance_generations) struct Preparation {
    pub(in crate::storage::maintenance_generations) storage: PathBuf,
    pub(in crate::storage::maintenance_generations) artifacts: PathBuf,
    pub(in crate::storage::maintenance_generations) binding: MemoryBox<PreparedTargetBinding>,
    pub(in crate::storage::maintenance_generations) floor: MemoryReservation,
}
