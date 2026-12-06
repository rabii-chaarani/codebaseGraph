use super::retire;
use super::{
    FixedControlError, Job, LegacyNativePreparationState, LegacyNativeWork, MemoryBox, Preparation,
};
use crate::storage::maintenance_legacy_generations_engine::{work, Action};
use crate::storage::maintenance_legacy_stream::association::AssociationSourceProgress;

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
