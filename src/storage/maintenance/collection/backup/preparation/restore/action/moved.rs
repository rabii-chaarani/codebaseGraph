use crate::storage::maintenance::collection::backup::{
    control_work, MemoryBox, PreparedPrivateMetadata, RootedDirectory,
};

use super::super::destination;
use super::{Bound, Outcome, Request};

mod origin;

#[inline(never)]
pub(super) fn prepare(
    request: &Request<'_>,
    metadata: MemoryBox<PreparedPrivateMetadata>,
    mut bound: Bound,
    source: &RootedDirectory,
    target: &RootedDirectory,
) -> Outcome {
    let payload = destination::payload(target, bound.control.record, request.cancel)?;
    if let Some(receipt) = origin::receipt(request, &bound, source, &payload)? {
        bound.control.source_receipt = Some(receipt);
    }
    bound.control.record.stage = 4;
    bound.control.epoch = request.expected.counter();
    control_work(
        metadata,
        &bound.control.encode(),
        request.memory,
        request.cancel,
    )
    .map(Some)
}
