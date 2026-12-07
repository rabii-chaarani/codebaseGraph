use std::path::Path;

use sha2::{Digest, Sha256};

use crate::storage::locks::{path_identity, FixedControlError, RootedDirectory};

use super::super::super::errors::{fixed_invalid, fixed_native};

use super::Site;

pub(in crate::storage::maintenance::lifecycle::workspace_gate::prepare) fn observe(
    root: &Path,
) -> Result<Site<'_>, FixedControlError> {
    let parent = root.parent().ok_or_else(fixed_invalid)?.to_owned();
    let parent_id = path_identity(&parent).map_err(fixed_native)?;
    let parent_directory = RootedDirectory::open_readonly_root(&parent, parent_id)?;
    let name = root
        .file_name()
        .and_then(|x| x.to_str())
        .ok_or_else(fixed_invalid)?
        .as_bytes();
    if name.is_empty() || name.len() > 255 || !name.is_ascii() {
        return Err(fixed_invalid());
    }
    let parent_path: [u8; 32] = Sha256::digest(parent.as_os_str().as_encoded_bytes()).into();

    Ok(Site {
        directory: parent_directory,
        parent,
        identity: parent_id,
        path_digest: parent_path,
        name,
    })
}
