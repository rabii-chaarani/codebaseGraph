#[cfg(windows)]
mod windows;

use super::DirectLayout;
use sha2::{Digest, Sha256};

pub(super) fn pair_digest(layout: &DirectLayout) -> [u8; 32] {
    // This new private control uses a lossless full native pair digest. Existing
    // writer/registration/journal paths retain their established layout keys.
    let mut hash = Sha256::new();
    #[cfg(unix)]
    {
        use std::os::unix::ffi::OsStrExt;
        hash.update(b"direct-marker-unix-v2");
        for path in [layout.db_path(), layout.manifest_path()] {
            let bytes = path.as_os_str().as_bytes();
            hash.update((bytes.len() as u64).to_le_bytes());
            hash.update(bytes);
        }
    }
    #[cfg(windows)]
    windows::hash_paths(&mut hash, layout);
    #[cfg(not(any(unix, windows)))]
    {
        hash.update(b"direct-marker-unsupported-v2");
        hash.update(layout.db_path().to_string_lossy().as_bytes());
        hash.update([0]);
        hash.update(layout.manifest_path().to_string_lossy().as_bytes());
    }
    hash.finalize().into()
}
