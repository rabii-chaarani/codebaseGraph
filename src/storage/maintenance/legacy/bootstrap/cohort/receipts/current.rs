use super::ReceiptProof;
use crate::storage::locks::{FixedControlError, RootedDirectory};

impl ReceiptProof {
    pub(in crate::storage::maintenance::legacy::bootstrap::cohort) fn current(
        &self,
        root: &RootedDirectory,
    ) -> Result<bool, FixedControlError> {
        let artifact = root.open_directory_readonly(b"artifacts")?;
        if artifact.identity() != self.artifact {
            return Ok(false);
        }
        self.cohort_stamp
            .recheck(&artifact.open_readonly_file(b".use-cohort.json")?)?;
        self.scope_stamp
            .recheck(&artifact.open_readonly_file(b".publication.binding")?)?;
        Ok(true)
    }
}
