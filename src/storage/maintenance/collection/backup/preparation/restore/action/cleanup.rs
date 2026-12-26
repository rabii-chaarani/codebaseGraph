use super::Handles;
use crate::storage::maintenance::collection::backup::{only_origin, RootedDirectory};

use super::{Bound, Outcome, Request};

mod receipt;
mod unknown;
mod verified;
mod work;

#[inline(never)]
pub(super) fn prepare(
    request: &Request<'_>,
    handles: Handles,
    bound: Bound,
    source: RootedDirectory,
) -> Outcome {
    let Some(stamp) = bound.control.source_receipt else {
        return unknown::retain(request, handles.metadata, &bound.control);
    };
    let mut scratch = [0; 4096];
    if !only_origin(&source, &mut scratch)? {
        return unknown::retain(request, handles.metadata, &bound.control);
    }
    let receipt = receipt::open(&source, stamp)?;
    verified::work(request, handles, bound, source, receipt, scratch)
}
