use crate::storage::maintenance::legacy::association::LegacyAssociation;
use crate::storage::maintenance::legacy::stream::step::PreparedLegacyStreamStep;
use std::fs::File;
use {
    crate::storage::maintenance::collection::budget::MemoryBox,
    crate::storage::maintenance::collection::budget::MemoryReservation,
};

// The complete result transfers the held source files out of admission.
#[allow(clippy::large_enum_variant)]
pub(crate) enum AssociationSourceProgress {
    Pending,
    Step(MemoryBox<PreparedLegacyStreamStep>),
    Complete {
        association: LegacyAssociation,
        database: File,
        manifest: File,
    },
}

pub(in crate::storage::maintenance::legacy::stream::association) struct AssociationComplete {
    pub(in crate::storage::maintenance::legacy::stream::association) association: LegacyAssociation,
    pub(in crate::storage::maintenance::legacy::stream::association) database: File,
    pub(in crate::storage::maintenance::legacy::stream::association) manifest: File,
    pub(in crate::storage::maintenance::legacy::stream::association) _floor: MemoryReservation,
}
