use super::AuthoringError;
use sha2::{Digest, Sha256};
use std::{fs, path::Path};
mod platform;
mod temporary;
pub fn write_atomically(path: &Path, content: &str) -> Result<String, AuthoringError> {
    let parent = path.parent().ok_or_else(|| {
        AuthoringError::invalid_request("destination path must have a parent directory")
    })?;
    fs::create_dir_all(parent).map_err(|error| {
        AuthoringError::io("create parent directory", &display_path(path), error)
    })?;

    let temp_path = temporary::write(path, content)?;
    if let Err(error) = platform::replace_file(&temp_path, path) {
        let _ = fs::remove_file(&temp_path);
        return Err(AuthoringError::io(
            "replace destination",
            &display_path(path),
            error,
        ));
    }

    platform::sync_directory(parent)
        .map_err(|error| AuthoringError::io("sync parent directory", &display_path(path), error))?;

    Ok(content_hash(content.as_bytes()))
}

pub fn content_hash(content: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(content);
    let digest = hasher.finalize();
    let mut output = String::with_capacity(digest.len() * 2);
    for byte in digest {
        output.push_str(&format!("{byte:02x}"));
    }
    output
}

pub fn display_path(path: &Path) -> String {
    path.to_string_lossy().replace('\\', "/")
}
