use crate::storage::maintenance::collection::backup::{
    changed, BackupAddress, FixedControlError, RestoreControl,
};

impl RestoreControl {
    pub(in crate::storage::maintenance::collection::backup) fn backup_address(
        &self,
    ) -> Result<BackupAddress, FixedControlError> {
        BackupAddress::parse(&self.record.name[..usize::from(self.record.name_len)])
            .ok_or_else(changed)
    }
}
