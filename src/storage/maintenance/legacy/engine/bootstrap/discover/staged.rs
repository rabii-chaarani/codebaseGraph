use crate::storage::maintenance::legacy::engine::{
    locks, staging, FixedControlError, RootedDirectory,
};

use std::path::Path;

pub(super) fn check(state: &Path, cancel: &dyn Fn() -> bool) -> Result<bool, FixedControlError> {
    let path = state.join("native-staging");
    let Ok(identity) = locks::path_identity(&path) else {
        return Ok(false);
    };
    let root = RootedDirectory::open_readonly_root(&path, identity)?;
    let mut found = false;
    let mut scratch = [0; 4096];
    root.visit_entries(&mut scratch, &mut |name| {
        if !cancel()
            && staging::staging_profile(name).is_some()
            && root.open_readonly_file(name).is_ok()
        {
            found = true;
        }
        Ok(())
    })?;
    Ok(found)
}
