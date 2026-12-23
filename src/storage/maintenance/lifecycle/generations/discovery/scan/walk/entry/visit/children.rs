use crate::storage::locks::RootedDirectory;
use crate::storage::maintenance::lifecycle::generation_gate::names::resource::{
    resource_name, resource_name_for,
};
use crate::storage::maintenance::lifecycle::generations::names::NAMES;

pub(super) fn inspect(
    directory: &RootedDirectory,
    unknown: &mut u64,
    category_complete: &mut bool,
) -> std::io::Result<()> {
    let mut names = [0; 4096];
    let manifest_lock = resource_name_for(b"manifest.json");
    directory.visit_entries(&mut names, &mut |name| {
        if !NAMES.contains(&name)
            && name != b"lease.lock"
            && name != b".database-use-family.lock"
            && name != resource_name().as_slice()
            && name != manifest_lock.as_slice()
            && name != b"graph.ldb.lock"
        {
            *unknown = unknown.saturating_add(1);
            *category_complete = false;
        }
        Ok(())
    })
}

#[cfg(test)]
mod tests;
