use super::chain::Chain;
use super::sequence::Sequence;
use super::staging::{StagingIssue, StagingPayloadCertificate};

impl Sequence {
    pub(super) fn start(
        &mut self,
        certificate: StagingPayloadCertificate,
    ) -> Result<(), StagingIssue> {
        let address = certificate.witness_address();
        let name = &address.name[..usize::from(address.name_len)];
        if self.current.is_some()
            || certificate.rows == 0
            || certificate.source_context != self.source_context
            || address.parent != self.root
            || self.previous_len > 0 && name <= &self.previous[..self.previous_len]
        {
            return Err(StagingIssue::Unknown);
        }
        self.previous[..name.len()].copy_from_slice(name);
        self.previous_len = name.len();
        self.current = Some(Chain {
            certificate,
            digest: [0; 32],
            ordinal: 0,
        });
        Ok(())
    }
}
