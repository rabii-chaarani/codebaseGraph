use super::*;
pub(super) fn acquire(dir: &Path) -> Result<File, String> {
    let lease = OpenOptions::new()
        .read(true)
        .write(true)
        .open(dir.join("lease"))
        .map_err(err)?;
    lease.lock_exclusive().map_err(err)?;
    Ok(lease)
}
pub(super) fn check(dir: &Path, path: &Path) -> Result<(), String> {
    if dir.join("retired").exists() || dir.join("receipt.json").exists() || !path.is_file() {
        return Err("build startup was retired before containment; no worker was spawned".into());
    }
    Ok(())
}
pub(super) fn read(path: &Path) -> Result<Launch, String> {
    let launch: Launch = serde_json::from_slice(&fs::read(path).map_err(err)?).map_err(err)?;
    Ok(launch)
}
