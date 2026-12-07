use crate::storage::maintenance::legacy::association::{
    chain_certificate, LegacyAssociationPreparation, LegacyIssue,
};

impl LegacyAssociationPreparation {
    pub(crate) fn acknowledge_cache(
        &mut self,
        certificate_digest: [u8; 32],
    ) -> Result<(), LegacyIssue> {
        let certificate = self.pending.ok_or(LegacyIssue::Unknown)?;
        if certificate.digest()? != certificate_digest {
            return Err(LegacyIssue::Changed);
        }
        chain_certificate(&mut self.certificate, &certificate)?;
        self.cache_count = self
            .cache_count
            .checked_add(1)
            .ok_or(LegacyIssue::Unknown)?;
        self.cache_loader_usable &= certificate.loader_usable;
        self.pending = None;
        Ok(())
    }
}
