use super::*;
pub(crate) fn store(root: &Path) -> Result<PathBuf> {
    let path = root.join(".codebaseGraph/syntax-v6");
    for dir in [path.parent().unwrap(), path.as_path()] {
        match dir.symlink_metadata() {
            Ok(m) if !m.is_dir() => return Err(invalid("unsafe syntax store directory")),
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => return Err(invalid(e)),
            _ => (),
        }
    }
    Ok(path)
}
pub(crate) fn checked_store(root: &Path) -> Result<PathBuf> {
    let dir = store(root)?;
    crate::api::materialization::check_receipt(root, &dir).map_err(failure)?;
    Ok(dir)
}

pub(super) fn missing(id: &str) -> Result<Value> {
    if id == "health" {
        return Ok(
            json!({"format":"syntax-v6","generation":null,"graph_readable":false,"freshness":"unknown","diagnostics":[],"pending_migration":true}),
        );
    }
    Err(ApiError::new(
        "migration_required",
        "syntax generation unavailable",
    ))
}
