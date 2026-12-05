use crate::storage::{
    inventory::DirectPair, locks::FixedFileStamp, maintenance_budget::MemoryReservation,
};
use std::path::PathBuf;

pub(in crate::storage::maintenance_projection::binding) struct Selectors {
    pub(in crate::storage::maintenance_projection::binding) managed: bool,
    pub(in crate::storage::maintenance_projection::binding) storage: PathBuf,
    pub(in crate::storage::maintenance_projection::binding) direct: DirectPair,
    pub(in crate::storage::maintenance_projection::binding) stamp: Option<FixedFileStamp>,
    pub(in crate::storage::maintenance_projection::binding) charge: Option<MemoryReservation>,
}
