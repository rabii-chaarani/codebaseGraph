use sha2::{Digest, Sha256};
use std::env;
use std::path::{Path, PathBuf};
pub(crate) fn repository_fingerprint(repo_root: &Path) -> String {
    let canonical = repo_root
        .canonicalize()
        .unwrap_or_else(|_| absolutize(repo_root));
    hex_digest(canonical.to_string_lossy().as_bytes())
}

pub(crate) fn stable_daemon_port(repo_root: &Path) -> u16 {
    let digest = Sha256::digest(repository_fingerprint(repo_root).as_bytes());
    let value = u16::from_be_bytes([digest[0], digest[1]]);
    41_000 + (value % 8_000)
}

pub(crate) fn service_id(fingerprint: &str) -> String {
    format!("io.codebasegraph.mcp.{}", &fingerprint[..16])
}

pub(super) fn hex_digest(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    digest.iter().map(|byte| format!("{byte:02x}")).collect()
}

pub(super) fn absolutize(path: &Path) -> PathBuf {
    if path.is_absolute() {
        path.to_path_buf()
    } else {
        env::current_dir()
            .unwrap_or_else(|_| PathBuf::from("."))
            .join(path)
    }
}
