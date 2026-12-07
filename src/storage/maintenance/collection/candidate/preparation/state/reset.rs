use super::CandidatePreparationState;

impl CandidatePreparationState {
    pub(crate) fn clear(&mut self) {
        self.backup.clear();
        self.generations.clear();
        self.legacy_jobs.clear();
        drop(self.legacy.take());
        drop(self.association.take());
        self.binding = None;
    }
    pub(in crate::storage::maintenance::collection::candidate::preparation) fn bind(
        &mut self,
        digest: [u8; 32],
    ) {
        if self.binding != Some(digest) {
            self.clear();
            self.binding = Some(digest);
        }
    }
}
