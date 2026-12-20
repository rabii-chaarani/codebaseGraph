use super::{observe::ObservedLeaf, BoundJob, WorkResult};
use crate::storage::maintenance::legacy::generations_engine::control::update::{
    after_unlink, Unlinked,
};
use crate::storage::maintenance::legacy::generations_engine::{
    boxed, LeafAction, LegacyNativeWork,
};

mod invalidation;
pub(in super::super) mod proof;

pub(super) fn prepare(bound: BoundJob<'_, '_>, mut observation: ObservedLeaf) -> WorkResult {
    let memory = bound.preparation.memory;
    proof::recheck(
        bound.preparation,
        &bound.verified.control,
        observation.file.as_mut(),
    )?;
    let update = after_unlink(
        &bound.metadata,
        &bound.verified.control,
        memory,
        Unlinked::Leaf,
    )?;
    let invalidation = invalidation::prepare(&bound)?;
    let action = LeafAction {
        metadata: bound.metadata,
        update,
        control: bound.verified.control,
        name: observation.name,
        file: observation.file,
        invalidation,
    };
    LegacyNativeWork::prepare_leaf(bound.job, action, memory)
}
