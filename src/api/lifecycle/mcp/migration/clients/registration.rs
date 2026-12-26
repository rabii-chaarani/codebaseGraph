use super::*;
pub(super) fn prepare(
    path: PathBuf,
    adapter: &str,
    d: &McpServerDescriptor,
    url: &str,
) -> Result<Option<Change>, String> {
    if !path.try_exists().map_err(error)? {
        return Ok(None);
    }
    let before = config::read(&path)?;
    if !before.contains(url) {
        return Ok(None);
    }
    let after =
        convert(adapter, &before, d, url).map_err(|e| format!("{}: {e}", path.display()))?;
    if after.as_deref().unwrap_or(&before).contains(url) {
        return Err(format!(
            "Unrecognized server name at {}. Inspect this registration before migrating.",
            path.display()
        ));
    }
    Ok(after.map(|after| Change {
        path,
        before,
        after,
    }))
}

mod convert;
use convert::convert;
