use super::{LegacyEnrollmentAuthority, RootedDirectory};

impl LegacyEnrollmentAuthority<'_> {
    pub(crate) fn directory(&self) -> &RootedDirectory {
        self.directory
    }
    pub(crate) fn artifact_directory(&self) -> &RootedDirectory {
        self.artifact
    }
    pub(crate) fn member_directory(&self) -> &RootedDirectory {
        self.member
    }
}
