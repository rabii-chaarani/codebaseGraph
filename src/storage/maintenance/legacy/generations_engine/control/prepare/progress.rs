use super::{BoundJob, WorkResult};
use crate::storage::maintenance::legacy::generations_engine::{invalid, FINISH};
use crate::storage::maintenance::legacy::guard::LegacyPhase;

mod live;
mod publish;
mod terminal;

pub(super) fn prepare(bound: BoundJob<'_, '_>) -> WorkResult {
    let phase = bound.verified.phase;
    let stage = bound.verified.control.stage;
    if bound.verified.control.is_reset() || phase == LegacyPhase::Removed {
        return terminal::removed(bound);
    }
    if phase != LegacyPhase::Retiring {
        return Err(invalid());
    }
    if stage == FINISH {
        return terminal::finish(bound);
    }
    live::prepare(bound)
}
