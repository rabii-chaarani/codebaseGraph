use super::*;
pub(super) fn check_symlink(
    canonical_root: &Path,
    entry: &walkdir::DirEntry,
    source_path: &str,
) -> Result<(), Diagnostic> {
    if entry.file_type().is_symlink() {
        match fs::canonicalize(entry.path()) {
            Ok(target) if !target.starts_with(canonical_root) => {
                return Err(Diagnostic::error(
                    "path_outside_bundle_root",
                    source_path,
                    None,
                    "symlink target escapes the bundle root",
                ));
            }
            Ok(_) => {}
            Err(error) => {
                return Err(Diagnostic::error(
                    "io_read_failed",
                    source_path,
                    None,
                    format!("could not resolve symlink: {}", io_error_category(&error)),
                ));
            }
        }
    }
    Ok(())
}
