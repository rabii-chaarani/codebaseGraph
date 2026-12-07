use crate::storage::maintenance::collection::backup::{
    File, FixedControlError, FixedFileStamp, RootedDirectory,
};

use super::{Bound, Request};
use crate::storage::maintenance::lifecycle::origin::{
    observe_detached_artifact_origin, OriginObservation,
};

mod matches;
mod verified;

pub(super) fn receipt(
    request: &Request<'_>,
    bound: &Bound,
    source: &RootedDirectory,
    payload: &File,
) -> Result<Option<FixedFileStamp>, FixedControlError> {
    let observed = observe_detached_artifact_origin(
        &bound.root,
        source,
        payload,
        bound.address.key(),
        request.memory,
        request.cancel,
    );
    let Ok(OriginObservation::Observed(facts)) = observed else {
        return Ok(None);
    };
    verified::capture(&facts, source, bound.control.record)
}
