mod detach;
mod payload;
mod receipt;

use super::authorize::Opened;
use super::Plan;
use crate::storage::locks::FixedControlError;
use crate::storage::locks::RootedDirectory;
use crate::storage::maintenance::collection::budget::MutationGrant;
use crate::storage::maintenance::collection::candidate::{CandidateReport, LeafAction};

pub(super) fn apply(
    plan: &mut Plan<'_>,
    root: &RootedDirectory,
    source: &Opened,
    before: u64,
    grant: &mut MutationGrant,
    report: &mut CandidateReport,
    changed: &mut bool,
) -> Result<(), FixedControlError> {
    let mut effect = Effect {
        plan,
        root,
        source,
        changed,
    };
    match effect.plan.action {
        LeafAction::Detach => effect.detach(before, grant),
        LeafAction::UnlinkPayload => effect.unlink_payload(grant),
        LeafAction::UnlinkReceipt => effect.unlink_receipt(grant, report),
    }
}

struct Effect<'a, 'plan> {
    plan: &'a mut Plan<'plan>,
    root: &'a RootedDirectory,
    source: &'a Opened,
    changed: &'a mut bool,
}
