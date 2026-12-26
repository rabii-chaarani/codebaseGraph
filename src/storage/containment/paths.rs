use std::{borrow::Cow, fs, path::Path};

pub(super) fn anchor(path: &Path) -> Result<Cow<'_, Path>, String> {
    if path.is_absolute() {
        return Ok(Cow::Borrowed(path));
    }
    let cwd = std::env::current_dir().map_err(|error| error.to_string())?;
    Ok(Cow::Owned(cwd.join(path)))
}

pub(super) fn real_directory(path: &Path) -> bool {
    fs::symlink_metadata(path)
        .is_ok_and(|metadata| metadata.is_dir() && !metadata.file_type().is_symlink())
}
// Private recovery evidence can be reached through an ancestor alias (/var and
// /private/var on macOS). This comparison never changes destination-key inputs.
pub(super) fn same_private_directory(expected: &Path, observed: &Path) -> bool {
    if !real_directory(expected) || !real_directory(observed) {
        return false;
    }
    match (fs::canonicalize(expected), fs::canonicalize(observed)) {
        (Ok(expected), Ok(observed)) => expected == observed,
        _ => false,
    }
}
