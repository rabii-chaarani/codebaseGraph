use {
    crate::storage::maintenance::collection::budget::CleanupMemory,
    crate::storage::maintenance::collection::budget::MutationGrant,
};

use super::{
    AttemptOutcome, Cancellation, DriverError, LegacyQuiescenceConfirmation, TargetBinding,
};

/// Constructed on the dedicated thread; neither Driver nor Work need Send/Sync.
/// Work must own no storage authority, and Drop must perform no filesystem effects.
/// mutate only immutably borrows bulk Work; no bulk ownership may be moved into
/// the callback or destroyed there (including driver-held buffers).
/// Storage admission and all authority stay within
/// mutate, and only fixed, bounded hot frames may be consumed by inner callbacks.
pub(crate) trait MaintenanceDriver {
    type Work;
    fn desired_binding(&self) -> Option<TargetBinding> {
        None
    }
    /// Fixed status publication only, after all work/disposal/recovery ends.
    fn completed(&mut self, _outcome: AttemptOutcome) {}
    fn prepare(
        &mut self,
        binding: TargetBinding,
        cancellation: &Cancellation<'_>,
        memory: &CleanupMemory,
    ) -> Result<Option<Self::Work>, DriverError>;
    fn requires_legacy_confirmation(&self, _work: &Self::Work) -> bool {
        false
    }
    fn source_payloads_parked(&self) -> bool {
        false
    }
    fn mutate(
        &mut self,
        work: &Self::Work,
        grant: &mut MutationGrant,
        confirmation: Option<&LegacyQuiescenceConfirmation<'_>>,
    ) -> Result<AttemptOutcome, DriverError>;
    /// One advisory validation/disposal continuation, after the real permit and
    /// every storage authority have been released. Bulk Work remains owned by
    /// the driver loop throughout this call and its eventual destruction.
    fn finish(
        &mut self,
        _work: &mut Self::Work,
        outcome: AttemptOutcome,
        _cancellation: &Cancellation<'_>,
        _memory: &CleanupMemory,
    ) -> Result<AttemptOutcome, DriverError> {
        Ok(outcome)
    }
    /// Follow-up producer recovery starts only after every prepared payload and
    /// its source handles have been disposed outside the collector permit.
    fn after_disposal(
        &mut self,
        outcome: AttemptOutcome,
        _cancellation: &Cancellation<'_>,
        _memory: &CleanupMemory,
    ) -> Result<AttemptOutcome, DriverError> {
        Ok(outcome)
    }
}
