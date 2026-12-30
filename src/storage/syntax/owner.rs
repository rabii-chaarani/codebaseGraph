use super::{NativeError, Result};
use crate::storage::locks::{FileIdentity, RootedDirectory};
use std::io::Read;

pub(crate) fn verify_owner(store: &RootedDirectory, repo: FileIdentity) -> Result<()> {
    let mut record = Vec::new();
    store
        .open_readonly_file(b"syntax-owner")?
        .take(512)
        .read_to_end(&mut record)?;
    if record != owner_receipt(repo, store.identity())? {
        return Err(NativeError::InvalidInput(
            "syntax destination changed or is not owned by this repository".into(),
        ));
    }
    Ok(())
}

pub(crate) fn owner_receipt(repo: FileIdentity, store: FileIdentity) -> Result<Vec<u8>> {
    Ok(serde_json::to_vec(&("syntax-v6", repo, store))?)
}
