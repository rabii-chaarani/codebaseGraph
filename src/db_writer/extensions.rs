use crate::error::NativeError;
use std::io::Cursor;
use std::path::{Path, PathBuf};

// Both the prebuilt and source-built Ladybug 0.19.0 libraries resolve
// extensions from this ABI-compatible cache path. Seed it so packaged
// binaries never download extensions at runtime.
const LADYBUG_EXTENSION_CACHE_VERSIONS: [&str; 1] = ["0.19.0"];

mod environment;
mod platform;
mod seed;
use environment::ladybug_home_dir;
use platform::{bundled_extension_xz, ladybug_platform};
pub fn preseed_ladybug_extensions(include_fts: bool) -> Result<(), NativeError> {
    let home = ladybug_home_dir()?;
    let Some(platform) = ladybug_platform() else {
        return Ok(());
    };

    for &extension in selected(include_fts) {
        seed::seed(&home, platform, extension)?;
    }
    Ok(())
}
fn selected(include_fts: bool) -> &'static [&'static str] {
    if include_fts {
        &["json", "fts"]
    } else {
        &["json"]
    }
}
mod decompress;
use decompress::bundled_extension_bytes;
fn extension_dir(home: &Path, cache_version: &str, platform: &str, extension: &str) -> PathBuf {
    home.join(".lbdb")
        .join("extension")
        .join(cache_version)
        .join(platform)
        .join(extension)
}

#[cfg(test)]
mod tests;
