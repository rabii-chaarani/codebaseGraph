use super::hash_identity;
use crate::storage::inventory::MaintenanceTarget;
use crate::storage::locks::{FixedControlError, FixedControlProblem as Problem};
use crate::storage::maintenance_budget::CleanupMemory;
use crate::storage::maintenance_legacy_guard::invalid;
use crate::storage::maintenance_projection::{project_binding, BoundConfiguration};
use sha2::{Digest, Sha256};

pub(in crate::storage::maintenance_legacy_bootstrap) fn read(
    target: &MaintenanceTarget,
    memory: &CleanupMemory,
) -> Result<BoundConfiguration, FixedControlError> {
    project_binding(target, memory).map_err(|_| invalid(Problem::InvalidRecord))
}

pub(super) fn finish(mut hash: Sha256, config: &BoundConfiguration) -> [u8; 32] {
    for identity in [config.repository, config.state] {
        hash_identity(&mut hash, identity);
    }
    hash.update(config.config_path.as_os_str().as_encoded_bytes());
    if let Some(stamp) = config.config_stamp {
        hash.update(stamp.binding_digest());
    }
    hash.finalize().into()
}
