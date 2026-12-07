mod apply;
mod finish;
pub(super) mod prepare;

use super::super::{stream, MemoryBox};
use super::operation::StagingAction;
use super::state::StagingJob;

pub(in crate::storage::maintenance::legacy::engine) struct StagingWork {
    job: Option<MemoryBox<StagingJob>>,
    action: StagingAction,
    result: MemoryBox<Option<stream::CommittedLegacyStreamStep>>,
}
