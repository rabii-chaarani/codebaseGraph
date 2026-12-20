use super::{directory, BoundJob, WorkResult};
use crate::storage::maintenance::legacy::generations_engine::control::update::{
    after_unlink, Unlinked,
};
use crate::storage::maintenance::legacy::generations_engine::{
    optional_file, LeafAction, LegacyNativeWork,
};

pub(super) fn prepare(bound: BoundJob<'_, '_>) -> WorkResult {
    let control = bound.verified.control;
    let mut file = match directory::optional_pair(&bound.job, &control)? {
        Some((_, directory)) => optional_file(&directory, b"partition.json")?,
        None => None,
    };
    super::super::leaf::unlink::proof::recheck(bound.preparation, &control, file.as_mut())?;
    let update = after_unlink(
        &bound.metadata,
        &control,
        bound.preparation.memory,
        Unlinked::Cache,
    )?;
    let action = LeafAction {
        metadata: bound.metadata,
        update,
        control,
        name: b"partition.json".to_vec(),
        file,
        invalidation: None,
    };
    LegacyNativeWork::prepare_leaf(bound.job, action, bound.preparation.memory)
}
