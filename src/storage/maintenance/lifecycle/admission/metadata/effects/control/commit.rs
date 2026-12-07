use super::{AdmissionError, MutationGrant, PreparedControlUpdate, PrivateMetadataMutation};

impl PrivateMetadataMutation<'_> {
    pub(super) fn write_update(
        &mut self,
        update: &PreparedControlUpdate,
        grant: &mut MutationGrant,
    ) -> Result<(), AdmissionError> {
        use crate::storage::maintenance::lifecycle::controls as c;
        let selector = self.selector.file();
        let data = self.data[update.next.active];
        let (slot, rest) = update.images.as_slice().split_at(c::SLOT_BYTES);
        let (intent, commit) = rest.split_at(c::INTENT_BYTES);
        if !update.recovery {
            self.range(selector, c::COMMIT_BYTES as u64, intent, grant)?;
        }
        if update.effects >= 4 {
            self.range(data, 0, slot, grant)?;
        }
        self.range(selector, 0, commit, grant)?;
        Ok(())
    }
}
