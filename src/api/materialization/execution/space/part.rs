use super::policy::Part;
use crate::storage::locks::path_identity;
use std::path::Path;

pub(super) fn part(path: &Path) -> Option<Part> {
    let metadata = std::fs::symlink_metadata(path).ok()?;
    if !metadata.is_file() {
        return None;
    }
    let (device, id) = path_identity(path).ok()?.fixed_words();
    #[cfg(unix)]
    let size = crate::storage::inventory::allocation(&metadata)?;
    #[cfg(not(unix))]
    let size = fs2::FileExt::allocated_size(&std::fs::File::open(path).ok()?).ok()?;
    Some((device, id, size))
}
