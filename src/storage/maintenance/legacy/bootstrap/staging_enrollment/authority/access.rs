use super::{LegacyClosedVersion, LegacyStagingEnrollmentAuthority, RootedDirectory};

impl LegacyStagingEnrollmentAuthority<'_> {
    pub(crate) fn staging_directory(&self) -> &RootedDirectory {
        self.staging
    }
    pub(crate) fn closed_version(&self) -> LegacyClosedVersion {
        self.version
    }
}
