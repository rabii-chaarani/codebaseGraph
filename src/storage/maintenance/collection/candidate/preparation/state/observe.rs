use super::CandidatePreparationState;

impl CandidatePreparationState {
    pub(crate) fn has_parked_payloads(&self) -> bool {
        self.legacy.is_some()
            || self.association.is_some()
            || self.legacy_jobs.has_parked_payloads()
            || self.backup.has_parked_payloads()
            || self.generations.has_parked_payloads()
    }
    pub(crate) fn set_legacy_confirmation_metadata(
        &mut self,
        metadata: Option<(
            u64,
            Option<crate::storage::maintenance::lifecycle::admission::LegacyConfirmationSource>,
        )>,
    ) {
        self.legacy_metadata = metadata;
    }
    pub(crate) fn set_legacy_interest(&mut self, interest: bool) {
        self.legacy_interest = interest;
        self.legacy_jobs.set_legacy_interest(interest);
    }
}
