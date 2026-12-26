mod check;
mod construct;
mod identity;

use super::super::super::{StagingAssociation, StagingPayloadCertificate};
use crate::storage::maintenance::legacy::bootstrap::LegacyClosedVersion;

pub(super) struct SourceProof {
    association: StagingAssociation,
    pub(super) certificate: StagingPayloadCertificate,
    original: LegacyClosedVersion,
    current: LegacyClosedVersion,
}
