use super::*;

pub(super) fn seed(home: &Path, platform: &str, extension: &str) -> Result<(), NativeError> {
    let missing: Vec<(PathBuf, PathBuf)> = LADYBUG_EXTENSION_CACHE_VERSIONS
        .iter()
        .filter_map(|cache_version| {
            let extension_dir = extension_dir(home, cache_version, platform, extension);
            let extension_path = extension_dir.join(format!("lib{extension}.lbug_extension"));
            (!extension_path.exists()).then_some((extension_dir, extension_path))
        })
        .collect();
    if missing.is_empty() {
        return Ok(());
    }
    let Some(bytes) = bundled_extension_bytes(extension)? else {
        return Ok(());
    };
    for (extension_dir, extension_path) in missing {
        std::fs::create_dir_all(&extension_dir)?;
        std::fs::write(extension_path, &bytes)?;
    }
    Ok(())
}
