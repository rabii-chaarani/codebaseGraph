use super::super::destination;
use super::{moved, transport, Bound, Handles, Outcome, Request};
use crate::storage::maintenance::collection::backup::RootedDirectory;

pub(super) fn prepare(
    request: &Request<'_>,
    handles: Handles,
    bound: Bound,
    source: RootedDirectory,
    stage: u8,
) -> Outcome {
    let canonical = bound.address.canonical();
    let target = destination::open(&bound.shard, &canonical, bound.control.record)?;
    if stage == 3 {
        moved::prepare(request, handles.metadata, bound, &source, &target)
    } else {
        transport::prepare(request, handles, bound, source, &target)
    }
}
