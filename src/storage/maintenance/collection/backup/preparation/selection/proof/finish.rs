use crate::storage::maintenance::collection::backup::{
    BackupAddress, BackupPreparationState, BackupSource,
};

use super::{Outcome, Request};
use crate::storage::maintenance::legacy::stream::association::AssociationSourceProgress;

mod certify;
mod work;

#[inline(never)]
pub(super) fn prepare(
    request: &Request<'_>,
    state: &mut BackupPreparationState,
    address: BackupAddress,
    progress: AssociationSourceProgress,
) -> Outcome {
    let (association, database, manifest) = match progress {
        AssociationSourceProgress::Pending => return work::pending_work(request.memory).map(Some),
        AssociationSourceProgress::Step(step) => {
            return work::association_work(step, request.memory).map(Some)
        }
        AssociationSourceProgress::Complete {
            association,
            database,
            manifest,
        } => (association, database, manifest),
    };
    certify::complete(
        request,
        state,
        BackupSource {
            address,
            association,
            database,
            manifest,
        },
    )
}
