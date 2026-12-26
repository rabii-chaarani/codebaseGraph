use crate::storage::maintenance::legacy::engine::{locks, FixedControlError, RootedDirectory};

use std::path::Path;

mod leaf;

pub(super) fn check(storage: &Path, cancel: &dyn Fn() -> bool) -> Result<bool, FixedControlError> {
    let generations = storage.join("generations");
    let Ok(identity) = locks::path_identity(&generations) else {
        return Ok(false);
    };
    let root = RootedDirectory::open_readonly_root(&generations, identity)?;
    let mut found = false;
    let mut scratch = [0; 4096];
    root.visit_entries(&mut scratch, &mut |name| {
        if !cancel() && leaf::is_untracked(&root, name) {
            found = true;
        }
        Ok(())
    })?;
    Ok(found)
}
