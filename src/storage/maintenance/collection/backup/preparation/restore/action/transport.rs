use super::Handles;
use crate::storage::maintenance::collection::backup::{changed, RootedDirectory};

use super::{Bound, Outcome, Request};
use std::io;

mod payload;
mod recovered;
mod work;

#[inline(never)]
pub(super) fn prepare(
    request: &Request<'_>,
    handles: Handles,
    bound: Bound,
    source: RootedDirectory,
    target: &RootedDirectory,
) -> Outcome {
    if bound.control.record.stage != 2 {
        return Err(changed());
    }
    match source.open_readonly_file(b"partition.json") {
        Ok(file) => {
            payload::require(request, &bound, &file, target)?;
            work::prepare(request, handles, bound, source, file)
        }
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            recovered::finish(request, handles, bound, target)
        }
        Err(error) => Err(error.into()),
    }
}
