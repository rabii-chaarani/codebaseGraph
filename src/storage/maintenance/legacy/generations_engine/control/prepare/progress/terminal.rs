use super::{publish, BoundJob, WorkResult};
use crate::storage::maintenance::legacy::generations_engine::{
    invalid, prepare_transition, work, Action, RESET,
};
use crate::storage::maintenance::legacy::guard::LegacyPhase;

mod reset;

pub(super) fn removed(mut bound: BoundJob<'_, '_>) -> WorkResult {
    if bound.verified.phase != LegacyPhase::Removed {
        return Err(invalid());
    }
    if bound.verified.control.is_reset() {
        return reset::prepare(bound);
    }
    bound.verified.control.stage = RESET;
    publish::control(bound)
}

pub(super) fn finish(mut bound: BoundJob<'_, '_>) -> WorkResult {
    let memory = bound.preparation.memory;
    prepare_transition(&mut bound.job, LegacyPhase::Removed, memory)?;
    work(bound.job, Action::Finish, memory)
}
