use std::path::PathBuf;
use {
    crate::storage::inventory::DirectPair, crate::storage::locks::FixedFileStamp,
    crate::storage::maintenance::collection::budget::MemoryReservation,
};

pub(in crate::storage::maintenance::inspection::projection::binding) struct Selectors {
    pub(in crate::storage::maintenance::inspection::projection::binding) managed: bool,
    pub(in crate::storage::maintenance::inspection::projection::binding) storage: PathBuf,
    pub(in crate::storage::maintenance::inspection::projection::binding) direct: DirectPair,
    pub(in crate::storage::maintenance::inspection::projection::binding) stamp:
        Option<FixedFileStamp>,
    pub(in crate::storage::maintenance::inspection::projection::binding) charge:
        Option<MemoryReservation>,
}
