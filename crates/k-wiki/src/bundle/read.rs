use super::*;
pub(super) fn read_markdown(
    canonical_root: &Path,
    path: &Path,
    source_path: &str,
) -> Result<String, Diagnostic> {
    let canonical_path = fs::canonicalize(path).map_err(|error| {
        Diagnostic::error(
            "io_read_failed",
            source_path,
            None,
            format!(
                "could not resolve markdown file: {}",
                io_error_category(&error)
            ),
        )
    })?;
    if !canonical_path.starts_with(canonical_root) {
        return Err(Diagnostic::error(
            "path_outside_bundle_root",
            source_path,
            None,
            "markdown file escapes the bundle root",
        ));
    }
    read_bytes(path, source_path)
}
fn read_bytes(path: &Path, source_path: &str) -> Result<String, Diagnostic> {
    let bytes = fs::read(path).map_err(|error| {
        Diagnostic::error(
            "io_read_failed",
            source_path,
            None,
            format!(
                "could not read markdown file: {}",
                io_error_category(&error)
            ),
        )
    })?;
    decode(source_path, bytes)
}
pub(super) fn decode(source_path: &str, bytes: Vec<u8>) -> Result<String, Diagnostic> {
    String::from_utf8(bytes).map_err(|_| {
        Diagnostic::error(
            "invalid_utf8",
            source_path,
            None,
            "markdown files must be valid UTF-8",
        )
    })
}
