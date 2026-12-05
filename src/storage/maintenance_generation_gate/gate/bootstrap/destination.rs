use crate::error::NativeError;
use crate::storage::layout::{managed::ManagedLayout, root::FreshReferenceRoot};
use crate::storage::locks::{path_identity, LockMode, RootedDirectory, WriterLease};

pub(super) fn open(
    fresh: &FreshReferenceRoot,
    writer: &WriterLease,
) -> Result<(RootedDirectory, RootedDirectory), NativeError> {
    let layout = ManagedLayout::new(fresh.path());
    if !writer.verifies(&layout.writer_lock_path(), LockMode::Exclusive)?
        || path_identity(fresh.path())? != fresh.identity()
    {
        return Err(NativeError::InvalidInput(
            "generation_gate_fresh_writer_unverified".into(),
        ));
    }
    let root = RootedDirectory::open(fresh.path(), fresh.identity())?;
    let generations = root.open_directory_readonly(b"generations")?;
    let mut names = [0; 4096];
    let mut empty = true;
    generations.visit_entries(&mut names, &mut |_| {
        empty = false;
        Ok(())
    })?;
    if !empty {
        return Err(NativeError::InvalidInput(
            "generation_gate_fresh_namespace_not_empty".into(),
        ));
    }

    Ok((root, generations))
}
