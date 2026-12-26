use crate::storage::maintenance::legacy::association::SelectedBackupAssociationState;

impl SelectedBackupAssociationState {
    pub(crate) fn clear(&mut self) {
        drop(self.job.take());
        drop(self.transport.take());
    }
}
impl SelectedBackupAssociationState {
    pub(crate) fn needs_source_handles(&self) -> bool {
        self.job.is_none() && self.transport.as_ref().is_none_or(|t| !t.has_completed())
    }
}
