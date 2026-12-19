use super::*;
/// Bind the resource using the same local, absolute UTF-8 spelling sent to
/// Ladybug. Its Rust SDK converts paths through `display()`, and its pinned
/// native StorageUtils::expandPath expands a leading '~' and lexically removes
/// '..'. Reject those ambiguous forms before creating any coordination files;
/// resolving once also keeps guard and native open independent of later CWD
/// changes. This does not change persisted Direct writer/journal addresses.
pub(in crate::db_writer) fn guarded_native_path(db_path: &Path) -> Result<PathBuf, NativeError> {
    let spelling = literal::check(db_path)?;
    filename::filename(db_path, spelling)?;
    native::check_prefix(db_path, spelling)?;
    let absolute = if db_path.is_absolute() {
        db_path.to_path_buf()
    } else {
        std::env::current_dir()?.join(db_path)
    };
    if absolute.to_str().is_none() || !absolute.is_absolute() {
        return Err(NativeError::InvalidInput(
            "database_path_absolute_utf8_required".into(),
        ));
    }
    let native_path = native::normalize(absolute)?;
    native::check_encoding(&native_path)?;
    Ok(native_path)
}
