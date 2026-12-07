use crate::storage::locks::FixedControlError;
use crate::storage::maintenance::legacy::association::LegacyAssociation;
use crate::storage::maintenance::legacy::stream::association::state::result::AssociationComplete;
use std::fs::File;
use {
    crate::storage::maintenance::collection::budget::CleanupMemory,
    crate::storage::maintenance::collection::budget::MemoryBox,
};

pub(super) fn box_result(
    association: LegacyAssociation,
    database: File,
    manifest: File,
    memory: &CleanupMemory,
) -> Result<MemoryBox<AssociationComplete>, FixedControlError> {
    let floor = memory
        .reserve(std::mem::size_of::<AssociationComplete>())
        .map_err(FixedControlError::Resource)?;
    MemoryBox::new(
        AssociationComplete {
            association,
            database,
            manifest,
            _floor: floor,
        },
        memory,
    )
    .map_err(FixedControlError::Resource)
}
