use super::super::super::destination;
use super::{work, Bound, Handles, Outcome, Request};
use crate::storage::maintenance::collection::backup::effects::admission::PreparedMutation;
use crate::storage::maintenance::collection::backup::{File, RootedDirectory};

pub(super) fn work(
    request: &Request<'_>,
    handles: Handles,
    mut bound: Bound,
    source: RootedDirectory,
    receipt: Option<File>,
    scratch: [u8; 4096],
) -> Outcome {
    let record = bound.control.record;
    let canonical = bound.address.canonical();
    let destination = destination::open(&bound.shard, &canonical, record)?;
    drop((bound.database, bound.manifest));
    let (_restored, stamp) = destination::stamp(&destination, record, request.cancel)?;
    bound.control.epoch = request.expected.counter();
    work::cleanup(
        request,
        PreparedMutation {
            handles,
            control: bound.control,
        },
        stamp,
        source,
        receipt,
        scratch,
    )
}
