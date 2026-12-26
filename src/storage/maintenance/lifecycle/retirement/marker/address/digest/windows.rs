use super::{Digest, DirectLayout, Sha256};

pub(super) fn hash_paths(hash: &mut Sha256, layout: &DirectLayout) {
    use std::os::windows::ffi::OsStrExt;
    hash.update(b"direct-marker-windows-v2");
    for path in [layout.db_path(), layout.manifest_path()] {
        hash.update((path.as_os_str().encode_wide().count() as u64).to_le_bytes());
        for unit in path.as_os_str().encode_wide() {
            hash.update(unit.to_le_bytes());
        }
    }
}
