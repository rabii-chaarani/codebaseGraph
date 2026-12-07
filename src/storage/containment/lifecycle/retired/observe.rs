use crate::storage::containment::lifecycle::LifecycleProbe;
use std::{fs, path::Path};

pub(in crate::storage::containment::lifecycle) fn existing_marker_if_required(
    path: &Path,
    mode: LifecycleProbe,
) -> bool {
    !matches!(mode, LifecycleProbe::VerifyRetired)
        || fs::symlink_metadata(path.join("retired"))
            .is_ok_and(|metadata| metadata.is_file() && !metadata.file_type().is_symlink())
}
