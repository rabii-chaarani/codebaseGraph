use std::path::Path;

use crate::storage::locks::FixedControlError;
use crate::storage::maintenance::collection::budget::ResourceLimit;
use crate::storage::maintenance::lifecycle::ownership::ReferenceDomain;

pub(super) fn path_bytes(
    root: &Path,
    domain: &ReferenceDomain,
) -> Result<usize, FixedControlError> {
    root.as_os_str()
        .as_encoded_bytes()
        .len()
        .checked_add(domain.artifact_root().as_os_str().as_encoded_bytes().len())
        .and_then(|x| x.checked_add(2048))
        .and_then(|x| x.checked_mul(20))
        .and_then(|x| x.checked_add(32768))
        .ok_or(FixedControlError::Resource(
            ResourceLimit::ArithmeticOverflow,
        ))
}
