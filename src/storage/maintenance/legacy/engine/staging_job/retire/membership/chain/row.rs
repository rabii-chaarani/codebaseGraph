mod address;

use super::super::staging::{StagingIssue, StagingRowWitness, STAGING_ROW_BYTES};
use super::Chain;
use sha2::{Digest, Sha256};

impl Chain {
    pub(in crate::storage::maintenance::legacy::engine::staging_job::retire::membership) fn accept(
        &mut self,
        row: &StagingRowWitness,
    ) -> Result<(), StagingIssue> {
        if row.ordinal != self.ordinal || !address::matches(row, self.certificate.witness_address())
        {
            return Err(StagingIssue::Unknown);
        }
        let mut bytes = [0; STAGING_ROW_BYTES];
        row.encode(&mut bytes);
        let mut next = Sha256::new();
        next.update(b"CGLegacyStagingRowChain01");
        next.update(self.digest);
        next.update(bytes);
        self.digest = next.finalize().into();
        self.ordinal = self.ordinal.checked_add(1).ok_or(StagingIssue::Unknown)?;
        Ok(())
    }
}
