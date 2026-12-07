use crate::storage::maintenance::legacy::engine::LegacyPreparationState;

impl LegacyPreparationState {
    pub(crate) fn clear(&mut self) {
        self.interest = false;
        self.operator_required = false;
        self.request_metadata = None;
        drop(self.staging.take());
        self.native.clear();
    }
    pub(crate) fn needs_operator(&self) -> bool {
        self.operator_required
    }
    pub(crate) fn set_request_metadata(
        &mut self,
        metadata: Option<(
            u64,
            Option<crate::storage::maintenance::lifecycle::admission::LegacyConfirmationSource>,
        )>,
    ) {
        self.request_metadata = metadata;
    }
    pub(crate) fn has_parked_payloads(&self) -> bool {
        self.native.has_parked_payloads()
    }
    pub(crate) fn set_legacy_interest(&mut self, interest: bool) {
        self.interest |= interest;
    }
}
