use std::sync::Condvar;
use std::time::{Duration, Instant};

use super::super::super::control::Control;
use super::super::super::{AttemptOutcome, AttemptRecord, DriverError, TargetBinding, Trigger};
use super::super::Attempt;

pub(super) fn record(
    control: &mut Control,
    wake: &Condvar,
    attempt: &Attempt,
    origin: &Instant,
    outcome: AttemptOutcome,
    desired: Option<TargetBinding>,
    parked: bool,
) {
    control.snapshot.running = false;
    control.source_payloads_parked = parked;
    if control.generation == attempt.generation {
        control.snapshot.last_attempt = Some(AttemptRecord {
            binding: attempt.binding,
            generation: attempt.generation,
            request_sequence: attempt.sequence,
            triggers: attempt.triggers,
            outcome,
        });
    }
    let completed_at = origin.elapsed();
    control.scheduler.complete(completed_at, outcome);
    rebind_after_observation(control, attempt, desired, completed_at);
    if control.confirmation {
        control.scheduler.pending |= Trigger::Continuation as u8;
    }
    control.snapshot.pending = control.scheduler.pending != 0;
    wake.notify_all();
}

fn rebind_after_observation(
    control: &mut Control,
    attempt: &Attempt,
    desired: Option<TargetBinding>,
    completed_at: Duration,
) {
    if let Some(binding) = desired
        .filter(|binding| control.generation == attempt.generation && *binding != control.binding)
    {
        if let Some(generation) = control.generation.checked_add(1) {
            control.publish_binding(binding, generation);
            // A placeholder handoff cannot delay the new target's first pass.
            control.scheduler.next_due = completed_at;
        } else {
            control.stopping = true;
            control.snapshot.failure = Some(DriverError::Preparation);
        }
    }
}
