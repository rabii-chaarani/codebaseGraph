mod build;
mod download;
mod libraries;
mod staging;
use super::extract_verified_source;
pub(super) use staging::ensure_fresh_root;
use std::path::{Path, PathBuf};

/// Fetch, verify, and build the approved OpenSSL release into a fresh private root.
pub fn prepare_openssl(root: &Path) -> Result<PathBuf, String> {
    ensure_fresh_root(root)?;
    let archive = root.join("openssl-3.6.2.tar.gz");
    download::verified(&archive)?;
    let source = root.join("source");
    extract_verified_source(&archive, root, &source)?;
    download::license(root, &source)?;
    let library_dir = root.join("build");
    build::configure(&source, &library_dir, &root.join("openssl-config"))?;
    build::install(&source)?;
    libraries::check(&library_dir)?;
    build::links(&library_dir)?;
    Ok(library_dir)
}
