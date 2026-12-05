use crate::storage::maintenance_budget::{MemoryBox, MemoryReservation};
use crate::storage::maintenance_legacy_association::LegacyAssociation;
use crate::storage::maintenance_legacy_stream::step::PreparedLegacyStreamStep;
use std::fs::File;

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

pub(in crate::storage::maintenance_legacy_stream::association) struct AssociationComplete {
    pub(in crate::storage::maintenance_legacy_stream::association) association: LegacyAssociation,
    pub(in crate::storage::maintenance_legacy_stream::association) database: File,
    pub(in crate::storage::maintenance_legacy_stream::association) manifest: File,
    pub(in crate::storage::maintenance_legacy_stream::association) _floor: MemoryReservation,
}
