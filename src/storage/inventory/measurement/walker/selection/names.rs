//! Names used while walking the state root. Configured paths elsewhere
//! are visited separately, so their final components cannot register an
//! unrelated entry in the state root.
use std::path::Path;

use crate::storage::inventory::MaintenanceTarget;

pub(in crate::storage::inventory::measurement::walker) struct LocalNames<'a> {
    pub(in crate::storage::inventory::measurement::walker) storage: Option<&'a [u8]>,
    pub(in crate::storage::inventory::measurement::walker) artifacts: Option<&'a [u8]>,
    pub(in crate::storage::inventory::measurement::walker) database: Option<&'a [u8]>,
    pub(in crate::storage::inventory::measurement::walker) manifest: Option<&'a [u8]>,
}

pub(in crate::storage::inventory::measurement::walker) fn local_names<'a>(
    target: &'a MaintenanceTarget,
    artifacts: Option<&'a Path>,
) -> LocalNames<'a> {
    let parent = target.state_root.as_path();
    let direct = target.direct_pair.as_ref();
    LocalNames {
        storage: child_name(target.storage_root.as_deref(), parent),
        artifacts: child_name(artifacts, parent),
        database: child_name(direct.map(|pair| pair.database.as_path()), parent),
        manifest: child_name(direct.map(|pair| pair.manifest.as_path()), parent),
    }
}

fn child_name<'a>(path: Option<&'a Path>, parent: &Path) -> Option<&'a [u8]> {
    path.filter(|path| path.parent() == Some(parent))
        .and_then(Path::file_name)
        .map(std::ffi::OsStr::as_encoded_bytes)
}
