use super::{LegacyEnrollmentAuthority, LegacyScopeKind, RootedDirectory};
use crate::storage::locks::{FileIdentity, FixedControlError};
use {
    crate::storage::maintenance::lifecycle::ownership::administrative_coverage_seal::Sealed,
    crate::storage::maintenance::lifecycle::ownership::AdministrativeCoverageAuthority,
};

impl Sealed for LegacyEnrollmentAuthority<'_> {}
impl AdministrativeCoverageAuthority for LegacyEnrollmentAuthority<'_> {
    fn directory(&self) -> &RootedDirectory {
        self.directory()
    }
    fn artifact_directory(&self) -> &RootedDirectory {
        self.artifact_directory()
    }
    fn writer_identity(&self) -> Result<FileIdentity, FixedControlError> {
        self.writer_identity()
    }
    fn artifact_use_identity(&self) -> Result<FileIdentity, FixedControlError> {
        self.artifact_use_identity()
    }
    fn proposed_artifact_incarnation(&self) -> [u8; 32] {
        self.proposed_artifact_incarnation()
    }
    fn is_administrative(&self) -> bool {
        self.kind == LegacyScopeKind::ManagedAdministration
    }
}
