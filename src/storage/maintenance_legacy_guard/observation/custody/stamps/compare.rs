use super::{File, FixedControlError, FixedFileStamp, Stamps};

impl Stamps {
    pub(in crate::storage::maintenance_legacy_guard::observation) fn recheck(
        &self,
        state: &File,
        gate: &File,
    ) -> Result<FixedFileStamp, FixedControlError> {
        self.state.recheck(state)?;
        self.gate.recheck(gate)?;
        Ok(self.state)
    }
}
