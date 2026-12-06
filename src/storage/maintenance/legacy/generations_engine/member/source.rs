use crate::storage::maintenance::legacy::bootstrap::LegacyClosedVersion;
use crate::storage::maintenance::legacy::generations_engine::Job;
use crate::storage::maintenance::legacy::guard::LegacyPhase;

impl Job {
    pub(in super::super) fn closed_version(&self) -> LegacyClosedVersion {
        self.owner.as_ref().unwrap().closed_version()
    }

    pub(in super::super) fn direct_retirement_completed(&self) -> bool {
        self.mode.is_direct() && self.closed_version().phase() == LegacyPhase::Removed
    }
}
