mod receipt;

use super::super::work::evidence::Retirement;
use super::{Apply, CandidateReport, FixedControlError, MutationGrant};
use crate::storage::maintenance::collection::candidate::terminal::path::workspace_parent;
use crate::storage::maintenance::lifecycle::controls::TerminalWorkspaceLease;

impl Retirement {
    pub(super) fn apply(
        &self,
        lease: &TerminalWorkspaceLease<'_>,
        grant: &mut MutationGrant,
        report: &mut CandidateReport,
    ) -> Result<(), FixedControlError> {
        if lease.origin_scope() != self.scope {
            return Err(Apply::invalid());
        }
        let root = lease.directory();
        let (registry, mut receipt) = self.open_receipt(root)?;
        let parent_dir = workspace_parent(root, &self.parent)?;
        let mut apply = Apply {
            work: self,
            root,
            parent: parent_dir.as_ref().unwrap_or(root),
            registry: &registry,
            receipt: &mut receipt,
        };
        apply.advance(grant, report)
    }
}
