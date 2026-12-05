use crate::error::NativeError;
use crate::storage::managed::generation::bundle::paths::ensure_regular_file;
use sha2::{Digest, Sha256};
use std::{fs, io::Read, path::Path};

pub(super) fn validate_search_checksum(path: &Path, expected: &str) -> Result<(), NativeError> {
    ensure_regular_file(path)?;
    if sha256_path(path)? != expected {
        return Err(NativeError::InvalidInput(format!(
            "managed search sidecar checksum mismatch: {}",
            path.display()
        )));
    }
    Ok(())
}

fn sha256_path(path: &Path) -> Result<String, NativeError> {
    let mut file = fs::File::open(path)?;
    let mut digest = Sha256::new();
    let mut buffer = [0_u8; 64 * 1024];
    loop {
        let read = file.read(&mut buffer)?;
        if read == 0 {
            break;
        }
        digest.update(&buffer[..read]);
    }
    Ok(format!("{:x}", digest.finalize()))
}
