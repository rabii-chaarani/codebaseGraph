use super::super::{StagingIssue, StagingPayloadCertificate};
use super::{Account, Digest};

impl Account {
    pub(in crate::storage::maintenance::legacy::staging::replay) fn record(
        &mut self,
        certificate: &StagingPayloadCertificate,
        rows: u64,
    ) -> Result<(), StagingIssue> {
        self.digest.update(certificate.certificate_digest());
        self.payloads = self.payloads.checked_add(1).ok_or(StagingIssue::Unknown)?;
        self.rows = self.rows.checked_add(rows).ok_or(StagingIssue::Unknown)?;
        Ok(())
    }
}
