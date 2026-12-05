mod evidence;
mod lease;
mod prelease;
mod retired;

#[cfg(test)]
mod tests;
#[cfg(test)]
pub(crate) use self::tests::lifecycle_empty_with_owned;

use super::paths::real_directory;
use std::path::Path;

#[derive(Clone, Copy)]
pub(super) enum LifecycleProbe {
    Retire,
    VerifyRetired,
}

pub(super) fn probe_lifecycle_mode(path: &Path, mode: LifecycleProbe) -> Result<bool, String> {
    if !real_directory(path) || !retired::existing_marker_if_required(path, mode) {
        return Ok(false);
    }
    let _lease = match lease::try_existing_lease(path) {
        lease::LeaseProbe::Held(lease) => lease,
        lease::LeaseProbe::Missing => return prelease::resolve_missing_lease(path, mode),
        lease::LeaseProbe::Unavailable => return Ok(false),
    };
    if !evidence::ordinary_lifecycle_empty(path)? {
        return Ok(false);
    }
    retired::complete_probe(path, mode)
}
