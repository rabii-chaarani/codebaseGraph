use super::{BoundJob, WorkResult};
use crate::storage::maintenance::legacy::generations_engine::{
    invalid, prepare_cache, prepare_root, CACHE, ROOT,
};

mod leaf;

pub(super) fn prepare(bound: BoundJob<'_, '_>) -> WorkResult {
    let control = &bound.verified.control;
    if control.stage == ROOT {
        return prepare_root(
            bound.job,
            bound.metadata,
            bound.verified.control,
            bound.preparation.memory,
        );
    }
    if control.index == CACHE {
        return prepare_cache(
            bound.preparation.target,
            bound.preparation.domain,
            bound.job,
            bound.metadata,
            bound.verified.control,
            bound.verified.original.ok_or_else(invalid)?,
            bound.preparation.memory,
            bound.preparation.cancel,
        );
    }
    leaf::prepare(bound)
}
