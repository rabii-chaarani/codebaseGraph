use super::{legacy, DirectLayout};
use crate::storage::maintenance::lifecycle::retirement::marker::hex_key;
use sha2::{Digest, Sha256};

pub(super) fn default_paths(layout: &DirectLayout) -> bool {
    let Some(parent) = layout.db_path().parent() else {
        return false;
    };
    parent
        .file_name()
        .is_some_and(|name| name == ".codebaseGraph")
        && layout.manifest_path() == parent.join("manifest.json")
}

pub(super) fn matches(layout: &DirectLayout, binding: &legacy::Binding) -> bool {
    if binding.kind != legacy::LegacyScopeKind::DefaultDirect
        || layout
            .db_path()
            .file_name()
            .map(|name| name.as_encoded_bytes())
            != Some(&binding.database[..binding.database_len])
    {
        return false;
    }
    let mut hash = Sha256::new();
    hash.update(layout.db_path().as_os_str().as_encoded_bytes());
    hash.update([0]);
    hash.update(layout.manifest_path().as_os_str().as_encoded_bytes());
    binding.key == hex_key(&hash.finalize().into())
}
