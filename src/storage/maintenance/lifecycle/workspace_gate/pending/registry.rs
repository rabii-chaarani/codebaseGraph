use std::path::{Path, PathBuf};

use sha2::{Digest, Sha256};

use crate::storage::locks::FixedControlError;
use crate::storage::maintenance::lifecycle::ownership::ReferenceDomain;

use super::super::errors::fixed_invalid;
use super::super::record::spec::RemovalSpec;

pub(super) fn path(
    domain: &ReferenceDomain,
    state_root: Option<&Path>,
    spec: &RemovalSpec,
) -> Result<PathBuf, FixedControlError> {
    let parent = domain
        .workspace_registry(spec.kind, state_root)
        .ok_or_else(fixed_invalid)?;
    if <[u8; 32]>::from(Sha256::digest(parent.as_os_str().as_encoded_bytes())) != spec.parent_path {
        return Err(fixed_invalid());
    }
    let name = std::str::from_utf8(&spec.name[..usize::from(spec.name_len)])
        .map_err(|_| fixed_invalid())?;
    Ok(parent.join(name))
}
