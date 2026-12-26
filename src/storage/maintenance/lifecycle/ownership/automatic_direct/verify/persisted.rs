use super::{FixedControlError, PreparedAutomaticDirect, RootedDirectory};
use {
    crate::storage::locks::read_fixed_range,
    crate::storage::maintenance::lifecycle::ownership::automatic_direct::errors::changed,
    crate::storage::maintenance::lifecycle::ownership::automatic_direct::COHORT_FILE,
    crate::storage::maintenance::lifecycle::ownership::REFERENCE_EPOCH_FILE,
};

impl PreparedAutomaticDirect {
    pub(super) fn verify_persisted(
        &mut self,
        artifact: &RootedDirectory,
    ) -> Result<(), FixedControlError> {
        let cohort = artifact.open_readonly_file(COHORT_FILE)?;
        self.cohort_stamp.recheck(&cohort)?;
        let epoch = artifact.open_readonly_file(REFERENCE_EPOCH_FILE.as_bytes())?;
        self.epoch_stamp.recheck(&epoch)?;
        read_fixed_range(&epoch, 0, &mut self.read)?;
        if self.read != self.epoch {
            return Err(changed());
        }
        Ok(())
    }
}
