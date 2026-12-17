use super::*;
use crate::storage::locks::{FileIdentity, RootedDirectory};
type Cleanup = (RootedDirectory, FileIdentity);
pub(super) fn identify(fresh: &FreshLifecycleFile, temp: &Path) -> Option<Cleanup> {
    let identity = crate::storage::locks::file_identity(fresh.file()).ok()?;
    let parent = temp.parent()?;
    let directory = crate::storage::locks::RootedDirectory::open(
        parent,
        crate::storage::locks::path_identity(parent).ok()?,
    )
    .ok()?;
    Some((directory, identity))
}
pub(super) fn remove(cleanup: Option<Cleanup>, temp: &Path) {
    if let Some((directory, identity)) = cleanup {
        if let Some(name) = temp.file_name() {
            let _ = directory.unlink_file(name.as_encoded_bytes(), identity);
        }
    }
}
