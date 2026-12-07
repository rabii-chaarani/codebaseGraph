use super::Enrolled;
use crate::storage::maintenance::legacy::bootstrap::LegacyStagingEnrollmentAuthority;

impl Enrolled {
    pub(in crate::storage::maintenance::legacy::bootstrap::staging_enrollment) fn authority(
        &self,
    ) -> LegacyStagingEnrollmentAuthority<'_> {
        LegacyStagingEnrollmentAuthority {
            root: &self.roots.root,
            staging: &self.roots.staging,
            _gate: &self.gate,
            version: self.owner.closed_version(),
        }
    }
}
