use crate::storage::maintenance::collection::backup::{
    BackupIssue, BackupPreparationState, CleanupMemory, MemoryBox, PreparedBackup,
};

impl BackupPreparationState {
    pub(crate) fn has_parked_payloads(&self) -> bool {
        self.certified.is_some() || self.selected.job.is_some() || self.selected.transport.is_some()
    }
    pub(crate) fn clear(&mut self) {
        self.certified = None;
        self.created = None;
        self.selected.clear();
        self.address = None;
    }
    pub(crate) fn accept_certified(
        &mut self,
        backup: PreparedBackup,
        memory: &CleanupMemory,
    ) -> Result<(), BackupIssue> {
        self.certified =
            Some(MemoryBox::new(backup, memory).map_err(|_| BackupIssue::ResourceLimit)?);
        Ok(())
    }
}
