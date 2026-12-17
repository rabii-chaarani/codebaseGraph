use super::*;
pub(super) fn normalized_windows_native_path(absolute: PathBuf) -> Result<PathBuf, NativeError> {
    use std::path::Prefix;
    let Some(Component::Prefix(prefix)) = absolute.components().next() else {
        return Err(NativeError::InvalidInput(
            "database_path_prefix_unsupported".into(),
        ));
    };
    let spelling = absolute
        .to_str()
        .ok_or_else(|| NativeError::InvalidInput("database_path_absolute_utf8_required".into()))?;
    match prefix.kind() {
        Prefix::VerbatimDisk(_) | Prefix::VerbatimUNC(_, _) => {
            super::verbatim::check(spelling, prefix.as_os_str().len())?;
            Ok(absolute)
        }
        Prefix::Disk(_) | Prefix::UNC(_, _) => super::ordinary::normalize(absolute),
        _ => Err(NativeError::InvalidInput(
            "database_path_prefix_unsupported".into(),
        )),
    }
}
