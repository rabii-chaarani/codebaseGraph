use super::*;
use crate::storage::direct::DirectStore;
use crate::storage::locks::RootedDirectory;
use std::path::Path;

pub(super) struct Bound {
    pub(super) root: RootedDirectory,
    pub(super) db: File,
    pub(super) wal: File,
}
pub(super) fn open(
    store: &DirectStore,
    pin: &CandidateReservation,
    validate: Validator,
) -> Result<Bound, NativeError> {
    let root = pin.root()?;
    let candidate = store.layout.db_candidate_path();
    let checkpoint = store.checkpoint_path();
    let mut db = root.open_readonly_file(name(&candidate))?;
    let mut wal = root.open_readonly_file(name(&checkpoint))?;
    if !pin.matches(&db)? || !validate(&mut db, &mut wal)? {
        return Err(unbound());
    }
    Ok(Bound { root, db, wal })
}
pub(super) fn name(path: &Path) -> &[u8] {
    // The rooted APIs reject empty and unsupported names.
    path.file_name().unwrap_or_default().as_encoded_bytes()
}
