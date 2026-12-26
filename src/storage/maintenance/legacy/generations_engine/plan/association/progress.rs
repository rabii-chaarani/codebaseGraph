use super::retire;
use super::{
    FixedControlError, Job, LegacyNativePreparationState, LegacyNativeWork, MemoryBox, Preparation,
};
use crate::storage::maintenance::legacy::stream::association::AssociationSourceProgress;
use {
    crate::storage::maintenance::legacy::generations_engine::work,
    crate::storage::maintenance::legacy::generations_engine::Action,
};

pub(super) fn apply(
    preparation: &Preparation<'_>,
    state: &mut LegacyNativePreparationState,
    mut job: MemoryBox<Job>,
    progress: AssociationSourceProgress,
) -> Result<Option<MemoryBox<LegacyNativeWork>>, FixedControlError> {
    match progress {
        AssociationSourceProgress::Pending => {
            state.job = Some(job);
            Ok(None)
        }
        AssociationSourceProgress::Step(step) => {
            work(job, Action::Association(step), preparation.memory)
        }
        AssociationSourceProgress::Complete {
            association,
            database,
            manifest,
        } => {
            job.proof = Some((association, database, manifest));
            retire::prepare(job, preparation.memory)
        }
    }
}
