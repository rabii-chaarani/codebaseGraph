use crate::storage::maintenance::collection::budget::{CleanupMemory, MutationGrant};
use crate::storage::maintenance::collection::candidate::CandidateReport;
use crate::storage::maintenance::legacy::generations_engine::Job;
use crate::storage::maintenance::legacy::stream::step::result::CommittedLegacyStreamStep;

pub(super) struct Application<'a> {
    pub(super) job: &'a mut Job,
    pub(super) grant: &'a mut MutationGrant,
    pub(super) memory: &'a CleanupMemory,
    pub(super) committed: &'a mut Option<CommittedLegacyStreamStep>,
    pub(super) report: &'a mut CandidateReport,
    pub(super) done: &'a mut bool,
}
