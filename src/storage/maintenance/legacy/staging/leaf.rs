mod admit;
mod prepare;
mod view;

pub(crate) use prepare::prepare_staging_leaf;

use super::{StagingAssociation, StagingPayloadCertificate};
use crate::storage::maintenance::collection::budget::MemoryReservation;
use crate::storage::maintenance::legacy::bootstrap::LegacyClosedVersion;
use std::fs::File;

/// Advisory per-leaf preparation from the actual completed rooted cohort reader.
/// Raw parsed certificates cannot construct this owner or its membership token.
pub(crate) struct PreparedStagingLeaf {
    _payload: File,
    association: StagingAssociation,
    certificate: StagingPayloadCertificate,
    original: LegacyClosedVersion,
    current: LegacyClosedVersion,
    _floor: MemoryReservation,
}
use view::StagingLeafMutation;
