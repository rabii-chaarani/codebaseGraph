mod profile;
pub(super) use profile::same;

use super::super::super::{staging_profile, RootedDirectory};
use super::super::{StagingIssue, StagingPayloadCertificate};
use super::Chunks;

impl Chunks {
    pub(in crate::storage::maintenance::legacy::staging::replay) fn check_payload(
        &self,
        certificate: &StagingPayloadCertificate,
        root: &RootedDirectory,
        context: [u8; 32],
    ) -> Result<(), StagingIssue> {
        let row = certificate.witness_address();
        if certificate.rows == 0
            || certificate.source_context != context
            || row.parent != root.identity()
            || row.ordinal != 0
        {
            return Err(StagingIssue::Unknown);
        }
        let name = &row.name[..usize::from(row.name_len)];
        if self.last_len > 0 && self.last_name[..self.last_len] >= *name {
            return Err(StagingIssue::Unknown);
        }
        let profile = staging_profile(name).ok_or(StagingIssue::Unknown)?;
        if profile != row.profile {
            return Err(StagingIssue::Unknown);
        }
        profile::check(self.last_profile, profile)
    }
}
