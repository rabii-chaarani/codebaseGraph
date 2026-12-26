use super::*;
use std::io::Write;
mod private;
use private::create;
pub(super) fn backup(change: &Change, stamp: u128) -> Result<PathBuf, String> {
    let mut name = change.path.as_os_str().to_owned();
    name.push(format!(".v4-{stamp}.bak"));
    let path = PathBuf::from(name);
    create(&path, &change.before)?;
    Ok(path)
}
pub(super) fn publish(change: &Change, expected: &str, replacement: &str) -> Result<(), String> {
    let path = &change.path;
    let mut name = path.as_os_str().to_owned();
    name.push(format!(".migrate-{}.tmp", std::process::id()));
    let temp = PathBuf::from(name);
    create(&temp, replacement)?;
    let result = replace(&temp, path, expected);
    if result.is_err() {
        let _ = fs::remove_file(&temp);
    }
    result
}
fn replace(temp: &Path, path: &Path, expected: &str) -> Result<(), String> {
    if config::read(path)? != expected {
        return Err(format!("Concurrent edit to {}", path.display()));
    }
    fs::rename(temp, path).map_err(|e| format!("Cannot update {}: {e}", path.display()))
}
