use crate::storage::containment::{
    descriptor::probe_descriptor, paths::same_private_directory, BuildDescriptorV2, ExitOutcome,
};
use std::{fs, path::Path};

pub(in crate::storage::containment::lifecycle) fn verify_descriptor(
    path: &Path,
    bytes: &[u8],
) -> Result<bool, String> {
    let Ok(descriptor) = serde_json::from_slice::<BuildDescriptorV2>(bytes) else {
        return Ok(false);
    };
    if descriptor.version != 2 || !same_private_directory(&descriptor.lifecycle_dir, path) {
        return Ok(false);
    }
    let receipt = fs::read(path.join("receipt.json"))
        .ok()
        .and_then(|bytes| serde_json::from_slice::<ExitOutcome>(&bytes).ok())
        .is_some_and(|outcome| outcome.containment_empty);
    Ok(receipt || probe_descriptor(&descriptor)?)
}
