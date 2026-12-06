use super::super::{publish, BoundJob, WorkResult};
use crate::storage::maintenance::legacy::generations_engine::INSPECT;

mod inspect;
mod observe;
mod skip;
pub(super) mod unlink;

pub(super) fn prepare(mut bound: BoundJob<'_, '_>) -> WorkResult {
    let control = &mut bound.verified.control;
    if skip::advance(bound.job.mode, control) {
        return publish::control(bound);
    }
    let mut observation = observe::leaf(&bound.job, control.index)?;
    if control.stage == INSPECT {
        inspect::observe(
            bound.preparation,
            &bound.job,
            control,
            observation.file.as_mut(),
        )?;
        return publish::control(bound);
    }
    unlink::prepare(bound, observation)
}
