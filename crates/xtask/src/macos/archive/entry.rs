use super::{validate_path, SOURCE_TOP};
use std::{
    collections::BTreeSet,
    io::Read,
    path::{Path, PathBuf},
};

pub(super) fn inspect<R: Read>(
    entry: &tar::Entry<R>,
    seen: &mut BTreeSet<PathBuf>,
) -> Result<(bool, bool), String> {
    let path = entry
        .path()
        .map_err(|error| format!("invalid OpenSSL archive path: {error}"))?
        .into_owned();
    validate_path(&path)?;
    if !seen.insert(path.clone()) {
        return Err(format!(
            "duplicate path in verified OpenSSL archive: {}",
            path.display()
        ));
    }
    let entry_type = entry.header().entry_type();
    if !entry_type.is_file() && !entry_type.is_dir() {
        return Err(format!(
            "unsupported entry type in verified OpenSSL archive: {}",
            path.display()
        ));
    }
    Ok((
        path == Path::new(SOURCE_TOP) && entry_type.is_dir(),
        path == Path::new(SOURCE_TOP).join("LICENSE.txt") && entry_type.is_file(),
    ))
}
