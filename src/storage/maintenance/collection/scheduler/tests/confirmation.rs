use std::time::Duration;
use {
    crate::storage::maintenance::collection::budget::CleanupMemory,
    crate::storage::maintenance::collection::budget::MemoryBox,
    crate::storage::maintenance::collection::budget::MutationGrant,
};
use {
    crate::storage::maintenance::lifecycle::admission::prepare_legacy_confirmation_source,
    crate::storage::maintenance::lifecycle::admission::LegacyConfirmationSource,
};

use super::*;

/// Integration-test adapter: preparation stays offslot on the joined worker;
/// the callback receives a token only after real enqueue, admission and claim.
/// Callers qualifying dispatcher behavior supply the actual ExecutionDispatcher.
#[cfg(test)]
pub(crate) fn with_claimed_legacy_confirmation<A, W, P, C>(
    source_target: Option<&crate::storage::inventory::MaintenanceTarget>,
    admission: A,
    prepare: P,
    callback: C,
) -> DriverSnapshot
where
    A: MaintenanceAdmission,
    W: 'static,
    P: FnMut(
            &CleanupMemory,
            Option<(u64, Option<LegacyConfirmationSource>)>,
            Option<W>,
        ) -> Result<(TargetBinding, W), DriverError>
        + Send
        + 'static,
    C: for<'claim> FnMut(
            &W,
            Option<&LegacyQuiescenceConfirmation<'claim>>,
            &mut MutationGrant,
        ) -> Result<AttemptOutcome, DriverError>
        + Send
        + 'static,
{
    struct ConfirmedDriver<W, P, C> {
        prepare: P,
        callback: C,
        binding: Option<TargetBinding>,
        parked: Option<W>,
        continuing: bool,
        complete: bool,
    }
    impl<W, P, C> MaintenanceDriver for ConfirmedDriver<W, P, C>
    where
        P: FnMut(
            &CleanupMemory,
            Option<(u64, Option<LegacyConfirmationSource>)>,
            Option<W>,
        ) -> Result<(TargetBinding, W), DriverError>,
        C: for<'claim> FnMut(
            &W,
            Option<&LegacyQuiescenceConfirmation<'claim>>,
            &mut MutationGrant,
        ) -> Result<AttemptOutcome, DriverError>,
    {
        type Work = Option<W>;
        fn desired_binding(&self) -> Option<TargetBinding> {
            self.binding
        }
        fn prepare(
            &mut self,
            binding: TargetBinding,
            cancellation: &Cancellation<'_>,
            memory: &CleanupMemory,
        ) -> Result<Option<Self::Work>, DriverError> {
            if self.complete {
                return Ok(None);
            }
            let request = cancellation.legacy_confirmation_metadata();
            let (actual, work) = (self.prepare)(memory, request, self.parked.take())?;
            self.binding = Some(actual);
            // The first observation establishes the genuine target binding.
            // No absent advisory request can be promoted into a claimed token.
            if actual != binding || (request.is_none() && !self.continuing) {
                drop(work);
                return Ok(None);
            }
            Ok(Some(Some(work)))
        }
        fn requires_legacy_confirmation(&self, _: &Self::Work) -> bool {
            !self.continuing
        }
        fn mutate(
            &mut self,
            work: &Self::Work,
            grant: &mut MutationGrant,
            confirmation: Option<&LegacyQuiescenceConfirmation<'_>>,
        ) -> Result<AttemptOutcome, DriverError> {
            if !self.continuing && confirmation.is_none() {
                return Ok(AttemptOutcome::Deferred);
            }
            (self.callback)(
                work.as_ref().ok_or(DriverError::Preparation)?,
                confirmation,
                grant,
            )
        }
        fn finish(
            &mut self,
            work: &mut Self::Work,
            outcome: AttemptOutcome,
            _: &Cancellation<'_>,
            _: &CleanupMemory,
        ) -> Result<AttemptOutcome, DriverError> {
            if matches!(outcome, AttemptOutcome::Pending | AttemptOutcome::Deferred) {
                self.parked = work.take();
            }
            if outcome == AttemptOutcome::Pending {
                self.continuing = true;
            }
            self.complete = outcome == AttemptOutcome::Complete;
            Ok(outcome)
        }
    }
    let memory = CleanupMemory::new(8 * 1024 * 1024).unwrap();
    let source = source_target.map(|target| {
        let source = prepare_legacy_confirmation_source(target, &memory).unwrap();
        MemoryBox::new(source, &memory).unwrap()
    });
    let mut runtime = MaintenanceRuntime::start_with_interval(
        memory,
        TargetBinding([0; 32]),
        admission,
        move |_| {
            Ok(ConfirmedDriver::<W, P, C> {
                prepare,
                callback,
                binding: None,
                parked: None,
                continuing: false,
                complete: false,
            })
        },
        Duration::from_millis(1),
    )
    .unwrap();
    let handle = runtime.handle();
    let prepared = handle.wait_for_first_attempt();
    let mut attempted =
        handle.request_and_wait_with_source(Trigger::Health, Some(prepared.binding), source);
    // These are fresh dispatcher callbacks, with no replacement TRUE request.
    // The real accepted source capsule alone authorizes each continuation.
    for _ in 0..64 {
        if attempted.last_attempt.is_some_and(|attempt| {
            attempt.binding == attempted.binding
                && attempt.generation == attempted.generation
                && matches!(
                    attempt.outcome,
                    AttemptOutcome::Failed(_) | AttemptOutcome::Cancelled
                )
        }) || (attempted.last_attempt.is_some_and(|attempt| {
            attempt.binding == attempted.binding
                && attempt.generation == attempted.generation
                && attempt.outcome == AttemptOutcome::Complete
        }) && !attempted.pending)
        {
            break;
        }
        attempted = handle.request_and_wait(Trigger::Continuation, None);
    }
    runtime.stop_and_join();
    attempted
}
