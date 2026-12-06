use super::super::publish;
use super::{BoundJob, WorkResult};
use crate::storage::locks::path_identity;
use crate::storage::maintenance::legacy::generations_engine::{invalid, FINISH, UNLINK};

mod directory;
mod inspect;
mod unlink;

#[inline(never)]
pub(super) fn prepare(bound: BoundJob<'_, '_>) -> WorkResult {
    let original = bound.verified.original.ok_or_else(invalid)?;
    if !bound.job.mode.is_direct() {
        return Err(invalid());
    }
    // A shared modern cache needs the modern reference retirement protocol.
    // This role never converts old source membership into current reachability.
    if path_identity(bound.preparation.domain.artifact_root()).map_err(|_| invalid())?
        == bound.job.closed_version().cache_identity()
    {
        return finish(bound);
    }
    if bound.verified.control.stage == UNLINK {
        return unlink::prepare(bound);
    }
    inspect::prepare(bound, original)
}

fn finish(mut bound: BoundJob<'_, '_>) -> WorkResult {
    bound.verified.control.stage = FINISH;
    publish::control(bound)
}
