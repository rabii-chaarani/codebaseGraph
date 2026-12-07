use super::super::super::{recheck, RootedDirectory};
use super::super::{account::Account, StagingIssue, StagingRowWitness};
use super::{Segment, StagingPayloadCertificate};

impl Segment {
    pub(in crate::storage::maintenance::legacy::staging::replay) fn open(
        certificate: StagingPayloadCertificate,
        root: &RootedDirectory,
    ) -> Result<Self, StagingIssue> {
        let row = certificate.witness_address();
        let file = root.open_readonly_file(&row.name[..usize::from(row.name_len)])?;
        recheck(row.stamp, &file)?;
        Ok(Self {
            certificate,
            file,
            ordinal: 0,
            chain: [0; 32],
        })
    }

    pub(in crate::storage::maintenance::legacy::staging::replay) fn address(
        &self,
    ) -> &StagingRowWitness {
        self.certificate.witness_address()
    }

    pub(in crate::storage::maintenance::legacy::staging::replay) fn finish(
        self,
        root: &RootedDirectory,
        account: &mut Account,
    ) -> Result<(), StagingIssue> {
        if self.ordinal != self.certificate.rows || self.chain != self.certificate.witness_chain {
            return Err(StagingIssue::Changed);
        }
        let row = self.address();
        recheck(row.stamp, &self.file)?;
        let named = root.open_readonly_file(&row.name[..usize::from(row.name_len)])?;
        recheck(row.stamp, &named)?;
        drop(self.file);
        account.record(&self.certificate, self.ordinal)
    }
}
