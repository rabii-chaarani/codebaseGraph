use super::super::staging::StagingIssue;
use super::Sequence;
use sha2::Digest;

impl Sequence {
    pub(super) fn finish(&mut self) -> Result<(), StagingIssue> {
        let chain = self.current.take().ok_or(StagingIssue::Unknown)?;
        if chain.certificate.rows != chain.ordinal
            || chain.certificate.witness_chain != chain.digest
        {
            return Err(StagingIssue::Unknown);
        }
        self.digest.update(chain.certificate.certificate_digest());
        self.rows = self
            .rows
            .checked_add(chain.ordinal)
            .ok_or(StagingIssue::Unknown)?;
        self.payloads = self.payloads.checked_add(1).ok_or(StagingIssue::Unknown)?;
        Ok(())
    }
}
