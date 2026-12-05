use std::sync::{Condvar, MutexGuard};

use super::super::super::control::Control;
use super::super::super::{DriverLiveness, DriverSnapshot, TargetBinding};

pub(super) fn wait(
    wake: &Condvar,
    mut control: MutexGuard<'_, Control>,
    sequence: u64,
) -> DriverSnapshot {
    let binding = control.binding;
    let generation = control.generation;
    while !finished(&control, binding, generation, sequence) {
        control = wake.wait(control).unwrap_or_else(|e| e.into_inner());
    }
    control.snapshot
}

fn finished(control: &Control, binding: TargetBinding, generation: u64, sequence: u64) -> bool {
    control.binding != binding
        || control.generation != generation
        || matches!(
            control.snapshot.liveness,
            DriverLiveness::Stopped | DriverLiveness::Failed
        )
        || control.snapshot.last_attempt.is_some_and(|attempt| {
            attempt.binding == binding
                && attempt.generation == generation
                && attempt.request_sequence >= sequence
        })
}
