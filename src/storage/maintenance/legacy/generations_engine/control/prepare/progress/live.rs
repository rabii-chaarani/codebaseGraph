use super::{BoundJob, WorkResult};
use crate::storage::maintenance::legacy::generations_engine::{CACHE, ROOT};

mod cache;
mod leaf;
mod root;

pub(super) fn prepare(bound: BoundJob<'_, '_>) -> WorkResult {
    let control = &bound.verified.control;
    if control.stage == ROOT {
        return root::prepare(bound);
    }
    if control.index == CACHE {
        return cache::prepare(bound);
    }
    leaf::prepare(bound)
}
