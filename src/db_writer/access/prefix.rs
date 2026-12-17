use super::*;

pub(super) fn check(db_path: &Path, spelling: &str) -> Result<(), NativeError> {
    if spelling.ends_with('\\') || spelling.ends_with("\\.") {
        return Err(NativeError::InvalidInput(
            "database_path_requires_file_name".into(),
        ));
    }

    if db_path.components().any(unsupported)
        || (!db_path.is_absolute()
            && (db_path.has_root()
                || matches!(db_path.components().next(), Some(Component::Prefix(_)))))
    {
        return Err(NativeError::InvalidInput(
            "database_path_prefix_unsupported".into(),
        ));
    }
    Ok(())
}
fn unsupported(part: Component<'_>) -> bool {
    use std::path::Prefix;
    match part {
        Component::Prefix(prefix) => !matches!(
            prefix.kind(),
            Prefix::Disk(_)
                | Prefix::UNC(_, _)
                | Prefix::VerbatimDisk(_)
                | Prefix::VerbatimUNC(_, _)
        ),
        _ => false,
    }
}
