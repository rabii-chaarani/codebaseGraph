mod source;
pub(super) use source::Opened;
mod stream;

use super::{effect, Plan};
use crate::storage::locks::FixedControlError;
use crate::storage::maintenance::collection::budget::MutationGrant;
use crate::storage::maintenance::collection::candidate::CandidateReport;
use crate::storage::maintenance::lifecycle::admission::CanonicalMutation;

impl Plan<'_> {
    pub(super) fn apply(
        &mut self,
        mutation: &CanonicalMutation<'_>,
        grant: &mut MutationGrant,
        report: &mut CandidateReport,
        changed: &mut bool,
    ) -> Result<(), FixedControlError> {
        self.verify_stream(mutation, grant)?;
        let root = mutation.directory();
        let source = source::open(root, self.leaf, grant)?;
        effect::apply(
            self,
            root,
            &source,
            mutation.epoch().before,
            grant,
            report,
            changed,
        )
    }
}
