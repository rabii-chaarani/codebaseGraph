use crate::macos::{CRYPTO_SOURCE_NAME, SSL_SOURCE_NAME};
use std::{fs, path::Path};

pub(super) fn check(library_dir: &Path) -> Result<(), String> {
    for name in [SSL_SOURCE_NAME, CRYPTO_SOURCE_NAME] {
        let path = library_dir.join(name);
        let metadata = fs::symlink_metadata(&path).map_err(|error| {
            format!("OpenSSL build did not produce {}: {error}", path.display())
        })?;
        if !metadata.file_type().is_file() || metadata.len() == 0 {
            return Err(format!(
                "OpenSSL build output is not a regular library: {}",
                path.display()
            ));
        }
    }
    Ok(())
}
