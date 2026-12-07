use crate::storage::maintenance::collection::backup::RootedDirectory;

use crate::storage::maintenance::cursor::FairSelection;
use std::io;

mod leaf;

pub(super) fn visit(
    root: &RootedDirectory,
    selection: &mut FairSelection,
    cancel: &dyn Fn() -> bool,
) -> io::Result<()> {
    let mut root_scratch = [0; 4096];
    let mut shard_scratch = [0; 4096];
    root.visit_entries(&mut root_scratch, &mut |prefix| {
        require_active(cancel)?;
        if prefix.len() != 2
            || !prefix
                .iter()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(b))
        {
            return Ok(());
        }
        let shard = root.open_directory_readonly(prefix)?;
        shard.visit_entries(&mut shard_scratch, &mut |name| {
            leaf::observe(&shard, prefix, name, selection, cancel)
        })
    })
}

fn require_active(cancel: &dyn Fn() -> bool) -> io::Result<()> {
    if cancel() {
        return Err(io::ErrorKind::Interrupted.into());
    }
    Ok(())
}
