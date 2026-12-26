pub(super) mod configured;
mod physical;

use crate::storage::inventory::MaintenanceTarget;
use crate::storage::locks::{FileIdentity, FixedControlError};
use crate::storage::maintenance::collection::budget::CleanupMemory;
use sha2::{Digest, Sha256};
use std::path::Path;

pub(super) fn digest(
    target: &MaintenanceTarget,
    store: &Path,
    artifact: &Path,
    memory: &CleanupMemory,
) -> Result<[u8; 32], FixedControlError> {
    let _floor = memory.reserve(8192).map_err(FixedControlError::Resource)?;
    let config = configured::read(target, memory)?;
    let mut hash = Sha256::new();
    hash.update(b"CGLegacyRootCohortScope01");
    for path in [&target.repository_root, &target.state_root, &config.storage] {
        hash.update(path.as_os_str().as_encoded_bytes());
        hash.update([0]);
    }
    physical::hash_roots(&mut hash, [store, artifact], memory)?;
    Ok(configured::finish(hash, &config))
}

fn hash_identity(hash: &mut Sha256, identity: FileIdentity) {
    let (first, second) = identity.fixed_words();
    hash.update(first.to_le_bytes());
    hash.update(second.to_le_bytes());
}
