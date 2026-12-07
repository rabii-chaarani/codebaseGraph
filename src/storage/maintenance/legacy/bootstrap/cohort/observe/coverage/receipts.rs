use super::Coverage;
use crate::storage::locks::{
    FixedControlError, FixedControlKind as Kind, FixedFileStamp, RootedDirectory,
};
use crate::storage::maintenance::legacy::bootstrap::cohort::receipts::ReceiptProof;

impl Coverage {
    pub(in crate::storage::maintenance::legacy::bootstrap::cohort::observe) fn pin(
        self,
    ) -> Result<ReceiptProof, FixedControlError> {
        Ok(ReceiptProof {
            artifact: self.artifact.identity(),
            cohort_stamp: self.cohort_stamp,
            scope_stamp: self.scope_stamp,
            _artifact_pin: self.artifact.pin_handle()?,
        })
    }
}

pub(super) fn capture(
    artifact: &RootedDirectory,
) -> Result<(FixedFileStamp, FixedFileStamp), FixedControlError> {
    let cohort = FixedFileStamp::capture(
        &artifact.open_readonly_file(b".use-cohort.json")?,
        Kind::File,
    )?;
    let scope = FixedFileStamp::capture(
        &artifact.open_readonly_file(b".publication.binding")?,
        Kind::File,
    )?;
    Ok((cohort, scope))
}
