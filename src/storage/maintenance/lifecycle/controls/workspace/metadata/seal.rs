use crate::error::NativeError;
use crate::storage::locks::{FileIdentity, RootedDirectory};
use sha2::{Digest, Sha256};
use std::path::Path;
use {
    crate::storage::maintenance::lifecycle::controls::BINDING_NAME,
    crate::storage::maintenance::lifecycle::controls::WORKSPACE_DOMAIN_NAME,
    crate::storage::maintenance::lifecycle::controls::WORKSPACE_SCOPE_NAME,
};

mod member;

const FILES: [&[u8]; 7] = [
    WORKSPACE_SCOPE_NAME,
    WORKSPACE_DOMAIN_NAME,
    b".workspace.parent.json",
    b".reference-scope.json",
    b"journal.json",
    b"cleanup-barrier.json",
    BINDING_NAME,
];

pub(in super::super::super) fn workspace_metadata_seal(
    root: &Path,
    id: FileIdentity,
) -> Result<[u8; 32], NativeError> {
    let directory = RootedDirectory::open_readonly_root(root, id)?;
    let mut hash = Sha256::new();
    hash.update(b"CGW-METADATA-01");
    for name in FILES {
        hash.update(name);
        match directory.open_readonly_file(name) {
            Ok(file) => member::hash(&file, &mut hash)?,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => hash.update([0]),
            Err(error) => return Err(error.into()),
        }
    }
    Ok(hash.finalize().into())
}
