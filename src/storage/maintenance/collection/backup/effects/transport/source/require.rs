use crate::storage::maintenance::collection::backup::{
    changed, BackupRestoreRecord, FixedControlError, RestoreControl,
};

use super::Held;

impl Held<'_> {
    pub(in super::super) fn require_pair(
        &self,
        control: &RestoreControl,
    ) -> Result<(), FixedControlError> {
        control.database.recheck(self.database)?;
        control.manifest.recheck(self.manifest)
    }

    pub(in super::super) fn require_payload(
        &self,
        record: BackupRestoreRecord,
    ) -> Result<(), FixedControlError> {
        record.payload.recheck(self.payload)?;
        record
            .payload
            .recheck(&self.source.open_readonly_file(b"partition.json")?)
    }

    pub(in super::super) fn require_directory(
        &self,
        record: BackupRestoreRecord,
    ) -> Result<(), FixedControlError> {
        if self.source.identity() != record.source {
            return Err(changed());
        }
        Ok(())
    }
}
