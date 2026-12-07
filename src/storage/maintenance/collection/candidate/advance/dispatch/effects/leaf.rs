use super::super::super::leaf::{self, Plan};
use super::Work;
use crate::storage::locks::FixedControlError;
use crate::storage::maintenance::collection::budget::MutationGrant;
use crate::storage::maintenance::collection::candidate::CandidateReport;

pub(super) fn apply(
    work: &mut Work,
    grant: &mut MutationGrant,
    report: &mut CandidateReport,
    needs_disposal: &mut bool,
) -> Result<(), FixedControlError> {
    let Work::Leaf {
        ready,
        leaf,
        stamp,
        stream_stamp,
        held_file: _,
        payload_nonce,
        post_rename,
        action,
    } = work
    else {
        unreachable!("only retirement leaves are dispatched here")
    };
    let plan = Plan {
        leaf,
        stamp,
        stream_stamp,
        payload_nonce: *payload_nonce,
        post_rename,
        action: *action,
    };
    leaf::advance(ready, plan, grant, report, needs_disposal)
}
