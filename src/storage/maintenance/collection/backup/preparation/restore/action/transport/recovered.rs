use crate::storage::maintenance::collection::backup::{control_work, RootedDirectory};

use super::super::super::destination;
use super::{Bound, Handles, Outcome, Request};

pub(super) fn finish(
    request: &Request<'_>,
    handles: Handles,
    mut bound: Bound,
    target: &RootedDirectory,
) -> Outcome {
    let _restored = destination::payload(target, bound.control.record, request.cancel)?;
    bound.control.record.stage = 3;
    bound.control.epoch = request.expected.counter();
    control_work(
        handles.metadata,
        &bound.control.encode(),
        request.memory,
        request.cancel,
    )
    .map(Some)
}
